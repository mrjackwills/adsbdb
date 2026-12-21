### 2026-12-21

### Chores
+ upgrade to PostgreSQL 19, [70b436679f3ceefaa66b51699baebd7c85050022]
+ dependencies updated, [8adf9f9f27fbab875ee3438e2ac6fd8e47c0a990], [ffe8d931e27394680473de7b53532a41a1819abb], [8685a1798bbd1fa4c04d0829763a7fe63b9727b3]
+ .devcontainer updated, [16ef65b3fe42ca6c5f326a0e470ee5bbb63b5515], [4f7147c96aedb3746d7e54771969ea8b5fe83c36]

### Features
+ use PostgreSQL 19 RETURNING syntax, [5a34e2baa551ac2dc52c392676fc9eddb11e9deb]
+ use non_blocking tracing, [2feae22d484b7ab5feae07868127b43bd8a5aaa3]

### Fixes
+ use saturating arithmetic in model_incoming_request, [a5ef980e1b1adfacc5b4e0504c987cef9b0aeaaf]
+ use saturating arithmetic in n_numer, [1a7bd495e292e2f8938c53cdb7a553f178427805]
+ add timeout to scraper oneshot, [9693109937e4366aa4c60d2e59a135fdf42886da]
+ increase incoming_request msg buffer, [168ba7651af9dde6581bc3f870a33c3a9a4af1c2]
+ docker-compose ulimits, [ba6aaa7869b7928e14e47fc1313a37c9c9e96c58]
+ use transaction for ratelimit, closes #110, [c229f37208adcecd6cf2db3133797425d33013ed]

see <a href='https://github.com/mrjackwills/adsbdb/blob/main/CHANGELOG.md'>CHANGELOG.md</a> for more details
