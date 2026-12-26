# SPDX-License-Identifier: MIT
# Standalone guest build only. No installation, execution, or Cargo integration.
worker: worker.c
	$(CC) $(CPPFLAGS) $(CFLAGS) -std=c17 -Wall -Wextra -Werror -fPIE \
		$(LDFLAGS) -pie -Wl,-z,relro,-z,now -o $@ $< -lpacutils -lalpm
