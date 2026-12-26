//! Non-mutating Phase 1 boundary. No authorization result is a reusable grant.
use std::collections::HashMap;
use zbus::{connection, interface, message::Header, Connection};
use zbus_polkit::policykit1::{AuthorityProxy, CheckAuthorizationFlags, Subject};

const ACTION: &str = "io.github.desquerteur.caeloset.probe";
struct Helper;

fn granted(result: Option<(bool, bool)>) -> bool {
    matches!(result, Some((true, false)))
}

#[interface(name = "io.github.desquerteur.CaeloSet.Helper1")]
impl Helper {
    // No arguments on the wire. The bus, never the client, supplies the sender.
    async fn check_access(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &Connection,
    ) -> bool {
        let Ok(subject) = Subject::new_for_message_header(&header) else { return false };
        let Ok(authority) = AuthorityProxy::new(bus).await else { return false };
        let reply = authority.check_authorization(
            &subject,
            ACTION,
            &HashMap::new(),
            CheckAuthorizationFlags::empty(),
            "",
        ).await;
        granted(reply.ok().map(|r| (r.is_authorized, r.is_challenge)))
    }
}

fn main() -> zbus::Result<()> {
    zbus::block_on(async {
        let _bus = connection::Builder::system()
            .name("io.github.desquerteur.CaeloSet.Helper1")
            .serve_at("/io/github/desquerteur/CaeloSet/Helper1", Helper)
            .build().await?;
        std::future::pending::<()>().await;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_unambiguous_authorization_passes() {
        for case in [None, Some((false, false)), Some((false, true)), Some((true, true))] {
            assert!(!granted(case));
        }
        assert!(granted(Some((true, false))));
    }
}

#[cfg(test)]
mod private_bus;
