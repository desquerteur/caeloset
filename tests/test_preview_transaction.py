"""Executable requirements for a future locked backend. No installer or subprocess."""
from dataclasses import dataclass, replace
import unittest


@dataclass(frozen=True)
class Approval:
    sender: str
    transaction: str
    artifact_sha256: str
    previous: int
    offered: int


@dataclass(frozen=True)
class Plan:
    approval: Approval
    backend: str = "fixture-v1"
    package: str = "caeloset-preview"
    arch: str = "x86_64"
    extra_adds: tuple = ()
    removes: tuple = ()
    questions: tuple = ()
    complete: bool = True
    verified_local_file: bool = True


class MockTransaction:
    """One instance represents one prepared backend handle, not a second invocation."""

    def __init__(self, plan):
        self.plan = plan
        self.locked = True
        self.connected = True
        self.authorized = True
        self.outcome = None

    def close(self, outcome):
        if self.outcome is not None:
            raise RuntimeError("already closed")
        self.locked = False
        self.outcome = outcome


class Review:
    def __init__(self, handle, request, now):
        self.handle = handle
        self.request = request
        self.deadline = now + 60
        self.snapshot = handle.plan
        if not self.eligible(handle, now):
            handle.close("cancelled")

    def eligible(self, handle, now):
        expected = Plan(self.request)
        return (handle is self.handle and handle.locked and handle.connected
                and handle.authorized and handle.outcome is None and now < self.deadline
                and 0 < self.request.previous < self.request.offered
                and self.snapshot == handle.plan == expected)

    def tick(self, now):
        if self.handle.outcome is None and not self.eligible(self.handle, now):
            self.handle.close("cancelled")

    def finish(self, handle, reply, confirmed, now):
        if self.handle.outcome is not None:
            return False
        accepted = confirmed is True and reply == self.request and self.eligible(handle, now)
        self.handle.close("accepted" if accepted else "cancelled")
        return accepted


class TransactionContract(unittest.TestCase):
    def setUp(self):
        self.request = Approval(":1.57", "test-request-1", "ab" * 32, 1, 2)
        self.plan = Plan(self.request)

    def test_explicit_one_shot_consent(self):
        tx = MockTransaction(self.plan)
        review = Review(tx, self.request, 0)
        self.assertIsNone(tx.outcome)
        self.assertTrue(review.finish(tx, self.request, True, 10))
        self.assertFalse(review.finish(tx, self.request, True, 11))
        self.assertEqual(tx.outcome, "accepted")

    def test_reject_incomplete_or_expanded_plan_before_and_after_review(self):
        for change in (dict(backend="unknown"), dict(package="other"), dict(arch="any"),
                       dict(extra_adds=("dependency",)), dict(removes=("old",)),
                       dict(questions=("replace",)), dict(complete=False),
                       dict(verified_local_file=False)):
            for before in (True, False):
                with self.subTest(change=change, before=before):
                    bad = replace(self.plan, **change)
                    tx = MockTransaction(bad if before else self.plan)
                    review = Review(tx, self.request, 0)
                    if before:
                        self.assertEqual(tx.outcome, "cancelled")
                    tx.plan = bad
                    self.assertFalse(review.finish(tx, self.request, True, 5))
                    self.assertEqual(tx.outcome, "cancelled")

    def test_deny_replayed_or_mismatched_confirmation(self):
        for change in (dict(sender=":1.58"), dict(transaction="different"),
                       dict(artifact_sha256="cd" * 32), dict(previous=2), dict(offered=3)):
            with self.subTest(change=change):
                tx = MockTransaction(self.plan)
                review = Review(tx, self.request, 0)
                self.assertFalse(review.finish(tx, replace(self.request, **change), True, 5))
                self.assertEqual(tx.outcome, "cancelled")

    def test_reject_other_handle_even_with_identical_plan(self):
        tx = MockTransaction(self.plan)
        review = Review(tx, self.request, 0)
        other = MockTransaction(self.plan)
        self.assertFalse(review.finish(other, self.request, True, 5))
        self.assertEqual(tx.outcome, "cancelled")
        self.assertIsNone(other.outcome)

    def test_no_consent_or_lost_context(self):
        for case in ("disconnected", "expired", "denied", "unlocked", "declined", "missing"):
            with self.subTest(case=case):
                tx = MockTransaction(self.plan)
                review = Review(tx, self.request, 0)
                tx.connected = case != "disconnected"
                tx.authorized = case != "denied"
                tx.locked = case != "unlocked"
                consent = None if case == "missing" else case != "declined"
                self.assertFalse(review.finish(tx, self.request, consent, 60 if case == "expired" else 1))
                self.assertEqual(tx.outcome, "cancelled")

    def test_no_reply_releases_lock(self):
        tx = MockTransaction(self.plan)
        review = Review(tx, self.request, 0)
        review.tick(59)
        self.assertTrue(tx.locked)
        review.tick(60)
        self.assertFalse(tx.locked)
        self.assertEqual(tx.outcome, "cancelled")
        self.assertFalse(review.finish(tx, self.request, True, 61))

    def test_no_reinstall_or_downgrade(self):
        for previous in (2, 3):
            invalid = replace(self.request, previous=previous)
            tx = MockTransaction(Plan(invalid))
            Review(tx, invalid, 0)
            self.assertEqual(tx.outcome, "cancelled")


if __name__ == "__main__":
    unittest.main()
