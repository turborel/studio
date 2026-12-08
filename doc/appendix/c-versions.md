# Versions

[Contents](README.md)

Turborel Studio's version is the number of the Turborel release it is
made for, the same as the server's ([VERSIONING.md](../../VERSIONING.md)).
Studio 0.1.0 is made for Turborel 0.1.0, Turborel's first release.
Until the release is published, nothing about it is promised: its
behaviour and its files may change in any build.

| Studio | Turborel | Protocol |
|---|---|---|
| 0.1.0 | 0.1.0 | 1 |

Studio reaches a server through turborel-client, Turborel's own client
library, and opens an embedded database through Turborel's engine, the
`turborel` crate, both built from one commit of Turborel's main.
