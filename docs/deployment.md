# Moist Research · deployment example

Intended URL https://research.getmoist.dev/enlightenment/

Use a dedicated unprivileged service user, a separate writable private database directory and the unpacked application root as working directory. No SDK installation, credentials or robot network access on this host. Use a process environment like the following.

    PROFILE_MODE=public
    BASE_PATH=/enlightenment
    EMBODIMENT=browser
    PRESENTATION_MIRROR=none
    MIRROR=no
    BIND=127.0.0.1:3210
    DATABASE=/var/lib/enlightenment/public.sqlite

Keep the prefix on upstream requests. Example Caddy site alongside Zola

    research.getmoist.dev {
        redir /enlightenment /enlightenment/ 308
        handle /enlightenment/* {
            reverse_proxy 127.0.0.1:3210 {
                flush_interval -1
            }
        }
        handle {
            root * /srv/research/public
            file_server
        }
    }

Public mode limits starts to browser conditions. A Secure, HttpOnly, SameSite=Strict session cookie scopes archive, read, commands and SSE. Only a SHA-256 digest is stored separately from experiment data. Losing the cookie loses access. The host operator still owns the database. Use HTTPS, trust all applications on this origin, disable proxy caching and apply request, resource and retention limits before launch. No built-in quota, login or abuse prevention. Use separate databases for separate deployments. Never proxy local-research, even on a loopback listener.

The local profile defaults to loopback with an empty prefix and a trusted single user. A non-loopback bind forces public restrictions. make test-prefix exercises the public path on loopback Chromium including refresh, fonts and assets loaded by the UI, POST, SSE, archive, replay, report and downloads. No production rollout or Caddy service change is part of this milestone.
