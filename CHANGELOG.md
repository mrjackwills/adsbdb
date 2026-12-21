# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.8.0'>v0.8.0</a>
### 2026-12-21

### Chores
+ upgrade to PostgreSQL 19, [70b43667](https://github.com/mrjackwills/adsbdb/commit/70b436679f3ceefaa66b51699baebd7c85050022)
+ dependencies updated, [8adf9f9f](https://github.com/mrjackwills/adsbdb/commit/8adf9f9f27fbab875ee3438e2ac6fd8e47c0a990), [ffe8d931](https://github.com/mrjackwills/adsbdb/commit/ffe8d931e27394680473de7b53532a41a1819abb), [8685a179](https://github.com/mrjackwills/adsbdb/commit/8685a1798bbd1fa4c04d0829763a7fe63b9727b3)
+ .devcontainer updated, [16ef65b3](https://github.com/mrjackwills/adsbdb/commit/16ef65b3fe42ca6c5f326a0e470ee5bbb63b5515), [4f7147c9](https://github.com/mrjackwills/adsbdb/commit/4f7147c96aedb3746d7e54771969ea8b5fe83c36)

### Features
+ use PostgreSQL 19 RETURNING syntax, [5a34e2ba](https://github.com/mrjackwills/adsbdb/commit/5a34e2baa551ac2dc52c392676fc9eddb11e9deb)
+ use non_blocking tracing, [2feae22d](https://github.com/mrjackwills/adsbdb/commit/2feae22d484b7ab5feae07868127b43bd8a5aaa3)

### Fixes
+ use saturating arithmetic in model_incoming_request, [a5ef980e](https://github.com/mrjackwills/adsbdb/commit/a5ef980e1b1adfacc5b4e0504c987cef9b0aeaaf)
+ use saturating arithmetic in n_numer, [1a7bd495](https://github.com/mrjackwills/adsbdb/commit/1a7bd495e292e2f8938c53cdb7a553f178427805)
+ add timeout to scraper oneshot, [96931099](https://github.com/mrjackwills/adsbdb/commit/9693109937e4366aa4c60d2e59a135fdf42886da)
+ increase incoming_request msg buffer, [168ba765](https://github.com/mrjackwills/adsbdb/commit/168ba7651af9dde6581bc3f870a33c3a9a4af1c2)
+ docker-compose ulimits, [ba6aaa78](https://github.com/mrjackwills/adsbdb/commit/ba6aaa7869b7928e14e47fc1313a37c9c9e96c58)
+ use transaction for ratelimit, closes [#110](https://github.com/mrjackwills/adsbdb/issues/110), [c229f372](https://github.com/mrjackwills/adsbdb/commit/c229f37208adcecd6cf2db3133797425d33013ed)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.7.0'>v0.7.0</a>
### 2026-10-12

### Chores
+ .dev.docker-compose.yml updated, [af43c8d7](https://github.com/mrjackwills/adsbdb/commit/af43c8d71a4465783b85f25acc3c79d814cd7fcd)
+ .gitignore updated, [1241745e](https://github.com/mrjackwills/adsbdb/commit/1241745ec829e2637b7898bd74538c03e43c8a98)
+ create_release updated, [a8c2d5bb](https://github.com/mrjackwills/adsbdb/commit/a8c2d5bbf6fe8fb8220a6a9bc45c3c4918a11237)
+ dependencies updated, [182afe12](https://github.com/mrjackwills/adsbdb/commit/182afe12cb1fff3f372b35bafc3be9fe14025037), [5504e88e](https://github.com/mrjackwills/adsbdb/commit/5504e88ea853c026a7a4136f51476bbc36c87394)
+ run.sh updated, [ac891dc9](https://github.com/mrjackwills/adsbdb/commit/ac891dc9ce480f6a6e47f87e137b9c999a302da4)
+ Rust version update, [0073b69d](https://github.com/mrjackwills/adsbdb/commit/0073b69da956aad5b02f838ad72b2a34b6d1082c)
+ GitHub workflow updated, [9c8d3128](https://github.com/mrjackwills/adsbdb/commit/9c8d31288f9a665af128bd726ca54c6ae007077b)

### Docs
+ comments updated, [abc57dd7](https://github.com/mrjackwills/adsbdb/commit/abc57dd7db3364aa50555ef2c8b127b7998d3136), [2b5f02e2](https://github.com/mrjackwills/adsbdb/commit/2b5f02e2f3b00e9d65de0501ce5d1a161cace923), [349cecba](https://github.com/mrjackwills/adsbdb/commit/349cecbade736efaa7542ee631d2cc9d73951f93), [977233e2](https://github.com/mrjackwills/adsbdb/commit/977233e29dc5777988774dbda37702e82eebe87b)

### Features
+ improve postgres connection, [5676e457](https://github.com/mrjackwills/adsbdb/commit/5676e457d66eebd1272a2b9d85dabaf411351887)
+ improve redis connection, [35b47317](https://github.com/mrjackwills/adsbdb/commit/35b47317c12308d5540374c9d207b19aa1e46b92)
+ put db connection size into env, [65ab7b37](https://github.com/mrjackwills/adsbdb/commit/65ab7b379f150f92a715d73a52f4e492d2b5b865)
+ use crossfire for messaging, [bcef1649](https://github.com/mrjackwills/adsbdb/commit/bcef1649d151b0e69a2d2b69ca00526327c6751a)

### Fixes
+ deserialize_image_name for new image layout, [d9a64037](https://github.com/mrjackwills/adsbdb/commit/d9a64037af7134d4d9cd318f58e02050b99c30dd)
+ improve backup creation, [9ebac1f7](https://github.com/mrjackwills/adsbdb/commit/9ebac1f74e09b3edf65f49780eb6a8734f93cf10)
+ insert_cache use redis transaction, [1d3269fb](https://github.com/mrjackwills/adsbdb/commit/1d3269fb27c14707cddb996895a4c75acfb8a337)
+ parse_env parse err, [0d6c2caa](https://github.com/mrjackwills/adsbdb/commit/0d6c2caac945727e12047ba9a06a3b7564c31627)
+ photo & photo_url sql concat, [29acf572](https://github.com/mrjackwills/adsbdb/commit/29acf572db75d12405c008cffa8b4fd69d1454aa)
+ ratelimit atomic increase, [854a541e](https://github.com/mrjackwills/adsbdb/commit/854a541ec08f716b38a0a9213e9183ed3043a123)
+ url_photo URL bug, closes [#92](https://github.com/mrjackwills/adsbdb/issues/92), [1bd993ca](https://github.com/mrjackwills/adsbdb/commit/1bd993ca72bceb78b9326ffb6d7bfc0b8e9ca29d)
+ redis Dockerfile tweak, [13204480](https://github.com/mrjackwills/adsbdb/commit/13204480ae87d3373d677b744ca65408710d8c67), [d970915b](https://github.com/mrjackwills/adsbdb/commit/d970915bd69bca4021b96b2256f175c5a18165b7), [fe6e006b](https://github.com/mrjackwills/adsbdb/commit/fe6e006b703775c5841c11ab30cbd5c3ef5b6672)
+ redis_hash_to_struct! typo, [d58bf781](https://github.com/mrjackwills/adsbdb/commit/d58bf7817a210d25cb58f8e20113efd18c0a2659)
+ run.sh container setup, [862931ac](https://github.com/mrjackwills/adsbdb/commit/862931ac2acbc467340d70dfd197d88b63f44558), [e0bf94c4](https://github.com/mrjackwills/adsbdb/commit/e0bf94c4e39c2fa08e10a9287f74d060efc9a6e4)
+ save none path temp request with "other" key, [dadbde51](https://github.com/mrjackwills/adsbdb/commit/dadbde5179479d86f97a7e3359884de49c0247ea)
+ stats init/get, [4a4a6490](https://github.com/mrjackwills/adsbdb/commit/4a4a649069a1dca0808a8fe52ffeccd6eb56af77)
+ temp requests, [982a74a1](https://github.com/mrjackwills/adsbdb/commit/982a74a1c2a3d3824b22d0f17812e8aa7d7dee26)
+ use weekly rolling logs, [522b1af9](https://github.com/mrjackwills/adsbdb/commit/522b1af9128c2eba564a14f4f6eff5cd6c7f6132)

### Refactors
+ container creation & maintanence, [c510ef20](https://github.com/mrjackwills/adsbdb/commit/c510ef20cb14f48ca13bd3b6794c2bbf0dda5289)
+ de-normalize airports table, [68e06c76](https://github.com/mrjackwills/adsbdb/commit/68e06c76f306d4028e6cae589c7cd2fcd7942364)
+ incoming_request redis + added tests, [698394a4](https://github.com/mrjackwills/adsbdb/commit/698394a4a33f35de6903229f9ac020f9b541bce1)
+ migrations.sql, [997707a2](https://github.com/mrjackwills/adsbdb/commit/997707a221b969a15f5b585d47733c4e550868c1)
+ start_scraper, [3913da34](https://github.com/mrjackwills/adsbdb/commit/3913da34dc79c99184eec7a5faf495fc588d8932)
+ tracing_subscriber import, [34ea2f7f](https://github.com/mrjackwills/adsbdb/commit/34ea2f7f8a0241e33266b56fcf79a16ed90eb1d8)

### Reverts
+ elevation null, [a0aef09e](https://github.com/mrjackwills/adsbdb/commit/a0aef09ebe60c3061419503daee9ac98d1cf7c08)

### Tests
+ big test refactor, [17f3511b](https://github.com/mrjackwills/adsbdb/commit/17f3511b46a317c88f70789f723bda6420dbf9c5)
+ add stats total tests, [05a0a6ac](https://github.com/mrjackwills/adsbdb/commit/05a0a6ac5c2f195cfb9faff4dbb7ba3503847ef5)
+ fix broken tests, [2b1526ec](https://github.com/mrjackwills/adsbdb/commit/2b1526ec7fcd0368956bb45f7af5b03c8a28e151)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.5'>v0.6.5</a>
### 2026-07-16

### Chores
+ rust version bump, [ebd52b1c](https://github.com/mrjackwills/adsbdb/commit/ebd52b1c6aa45ba9b32e45afdca46953ba0f8060)
+ .devcontainer updated, [507958fb](https://github.com/mrjackwills/adsbdb/commit/507958fb997831d22631faaa6ad3d309402538f2)
+ dependencies updated, [56f22fca](https://github.com/mrjackwills/adsbdb/commit/56f22fca1fd47f012495d4c415bfdfb7dd135ce4), [b07d7c27](https://github.com/mrjackwills/adsbdb/commit/b07d7c270bfc876fcd99ebda4f6f808938d7e2f5), [f0a5c61b](https://github.com/mrjackwills/adsbdb/commit/f0a5c61be6fe5be5aacefa4f10dfe090bf83db49)
+ increase redis & posgtres memory limit, [b01a9dbf](https://github.com/mrjackwills/adsbdb/commit/b01a9dbfe2a23526fe087929adef03a9f24e8300)
+ Rust version bump, [981db947](https://github.com/mrjackwills/adsbdb/commit/981db9476ea8b13a1433506b0d0fec705756cf29)
+ sqlx prepare, [731f1c19](https://github.com/mrjackwills/adsbdb/commit/731f1c1999029c3444d69e37e810fa08f84204d8)

### Features
+ cache incoming requests, [f633059f](https://github.com/mrjackwills/adsbdb/commit/f633059ffd56b3a608ad6e687aa25d9838968bca)
+ postgresql tweaks, [c537d243](https://github.com/mrjackwills/adsbdb/commit/c537d24359582f9786b17a677e1949e53021e73a)

### Fixes
+ .devcontainer fixes, [3120bc49](https://github.com/mrjackwills/adsbdb/commit/3120bc4995761ac01b2f64e6c45cf68497215f7b)
+ Rhodes typo, closes [#79](https://github.com/mrjackwills/adsbdb/issues/79), [c0bef377](https://github.com/mrjackwills/adsbdb/commit/c0bef3777ecf91bbdbc6c3934b07d66793e9adb3)

### Refactors
+ dead code removed, [514cab31](https://github.com/mrjackwills/adsbdb/commit/514cab31c9088b132974a79f29298a066a1b6c39), [560f49ac](https://github.com/mrjackwills/adsbdb/commit/560f49ac78a5df3201dac87f96bd9f1742b2fc0d), [34de4c0c](https://github.com/mrjackwills/adsbdb/commit/34de4c0cf2b4e011b317183477ce32ebe5760e43)
+ improve random queries, [e27e4354](https://github.com/mrjackwills/adsbdb/commit/e27e4354f1b30dd576bfbf1de0af5c511f04d399)
+ improve request ip capture, [7985b6a9](https://github.com/mrjackwills/adsbdb/commit/7985b6a966988db5ac3651dc2ce9d8b08e172b12)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.4'>v0.6.4</a>
### 2026-04-22

### Chores
+ dependencies updated, [80c8e6ec](https://github.com/mrjackwills/adsbdb/commit/80c8e6ecdd1a2c26a567f0ea5db744d27bb426f9), [c3c616ba](https://github.com/mrjackwills/adsbdb/commit/c3c616ba847c709cc9d57d451774d26806c11433)

### Docs
+ comments/todos added, [65da94d6](https://github.com/mrjackwills/adsbdb/commit/65da94d65a099d38c258bbf8927ff22346845397)

### Features
+ limit certain stats vecs to 1 item, [8b535554](https://github.com/mrjackwills/adsbdb/commit/8b53555425d4bda910dcb42625ca1d911e85512d)

### Refactors
+ seperate some initial task spawns, [781cfba2](https://github.com/mrjackwills/adsbdb/commit/781cfba2d3acef741e28c1b35ea3057dc548337b)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.3'>v0.6.3</a>
### 2026-03-07

### Chores
+ GitHub workflow updated, [f2818875](https://github.com/mrjackwills/adsbdb/commit/f28188750e821a1a8bd33496af212ade57b162f9)
+ increase docker memory limits, [c2aa02b6](https://github.com/mrjackwills/adsbdb/commit/c2aa02b6a9b5ff5808a8e2ae01b5f35becd16d41)
+ dependencies updated, [3cf5348c](https://github.com/mrjackwills/adsbdb/commit/3cf5348c07f7849ff2392fcf95466695d9c1084f)
+ redis docker alpine version bump, [cf07358d](https://github.com/mrjackwills/adsbdb/commit/cf07358d2030908e0658b096c26eaaffc048c083)

### Fixes
+ set redis maxmemory & revoke policy, [70f48317](https://github.com/mrjackwills/adsbdb/commit/70f48317981875918b346b86ea1e730b64bcdc45)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.2'>v0.6.2</a>
### 2026-01-19

### Fixes
+ GitHub workflow fix, [ebc669ce](https://github.com/mrjackwills/adsbdb/commit/ebc669cecc8176b0ca2eade4725f11fd82a2dca6)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.1'>v0.6.1</a>
### 2026-01-12

### Chores
+ dependencies updated, [1d37d786](https://github.com/mrjackwills/adsbdb/commit/1d37d786cfc5f524d16cfbb90f1f0e885da8bd96), [ac223196](https://github.com/mrjackwills/adsbdb/commit/ac223196d81b4e8f7cdd867997120cbd741f6330)
+ Dockerfile updated, [d1dd6e0a](https://github.com/mrjackwills/adsbdb/commit/d1dd6e0a8afa0409997bcfae2c7eebef6bb84131)
+ Rust 1.92.0 linting, [936a4f8b](https://github.com/mrjackwills/adsbdb/commit/936a4f8b6afb621378a4c1e7e0bc7dc519c59efa)

### Features
+ upgrade to postgres 18, [e7bcf08e](https://github.com/mrjackwills/adsbdb/commit/e7bcf08e68ba9962e4ccfd072250c9e9391bbab0)

### Fixes
+ Chişinău IATA code, closes #/68, [7c3c73a3](https://github.com/mrjackwills/adsbdb/commit/7c3c73a3bdb551c48451440e8e8c46a0f44d078e)
+ init_postgres.sh, [d1b40879](https://github.com/mrjackwills/adsbdb/commit/d1b40879fe15678f2635c8141c438134d9d3215c)
+ remove Docker log limits, [9b7e0608](https://github.com/mrjackwills/adsbdb/commit/9b7e06088428c135aa9d0a70e6792fe662bf6be5)
+ stats re-seeding fix, [97854bdb](https://github.com/mrjackwills/adsbdb/commit/97854bdb0139b275285b4d2770ceefeb43b93456)

### Refactors
+ dead code removed, [7fdee760](https://github.com/mrjackwills/adsbdb/commit/7fdee76017f7fc8571fcdf4b4542fb8fa04effa0)

### Tests
* stats test fixed, [ee03f08e](https://github.com/mrjackwills/adsbdb/commit/ee03f08ed54974f7a6c4d5bc8551792fc14f01ae)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.6.0'>v0.6.0</a>
### 2025-11-07

### Chores
+ dependecies updated, [f6578306](https://github.com/mrjackwills/adsbdb/commit/f6578306d160ce7c47b59e55f0b92002b5ffe64c)
+ run.sh & init_postgres.sh updated, [5e4633f1](https://github.com/mrjackwills/adsbdb/commit/5e4633f14fa0d79a49816e2cb6bcd2780cba9288)
+ update api.Dockerfile, [22ed0345](https://github.com/mrjackwills/adsbdb/commit/22ed0345a22c85edda40320f6df88657740339b2)
+ update redis port, [552bacc6](https://github.com/mrjackwills/adsbdb/commit/552bacc67677de54a8e4eb48b2d44dd60bb0a2b0)

### Docs
+ test comment, [038ebe8c](https://github.com/mrjackwills/adsbdb/commit/038ebe8c3b4b9f0859e51ac1fd2bfe34d68e2137)

### Features
+ Independent database connections for each thread, [21bcdf1c](https://github.com/mrjackwills/adsbdb/commit/21bcdf1cff29faecbda68d9ee927f34fb8cef9ee)
+ update random flightroute, [e7f55bf6](https://github.com/mrjackwills/adsbdb/commit/e7f55bf6f6cfd9f21c0d9289d7ffad3248d27ca9)
+ use bounded async_channel instead of tokio::sync::mpsc, [bcc32f09](https://github.com/mrjackwills/adsbdb/commit/bcc32f098dec8a13ffb2379613033115ff8b4d71)

### Fixes
+ allow '+' in registrations, closes [#60](https://github.com/mrjackwills/adsbdb/issues/60), [14a4653d](https://github.com/mrjackwills/adsbdb/commit/14a4653d7707243bdb9cc11780e69faeb652d36b)
+ remove /ramdata usage, [2c12417e](https://github.com/mrjackwills/adsbdb/commit/2c12417e9a7ac936863cf5a3388b096d2c4f0e6d)
+ set max_wal_size using docker-compose.yml, [2972cc52](https://github.com/mrjackwills/adsbdb/commit/2972cc5254767fb0957979a0ddc6bd48e96c0f9b)
+ transparent errors, [de44d6ef](https://github.com/mrjackwills/adsbdb/commit/de44d6ef6dde3388a9dd4f49fb2d286f08edea03)

### Refactors
+ incoming_request_url table, [59f9c28a](https://github.com/mrjackwills/adsbdb/commit/59f9c28a093418410db5856f9681278841f62e58)
+ Incoming request remove transactions, [18252224](https://github.com/mrjackwills/adsbdb/commit/1825222454a9fe29e370d2e9705704f113e16819)
+ use try_joins, [273ba3ba](https://github.com/mrjackwills/adsbdb/commit/273ba3ba0bb9cece30a1809901f5fdf89a78c42f)

### Tests
+ additional registration validate tests, [e1a609db](https://github.com/mrjackwills/adsbdb/commit/e1a609dbc5fa0bb10bca7f5b1ac97ad5370c003b)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.5.0'>v0.5.0</a>
### 2025-10-13

### Chores
+ create_release.sh updated, [17bbef12](https://github.com/mrjackwills/adsbdb/commit/17bbef124551caa50db703038263901796aad0ea), [c2a24e83](https://github.com/mrjackwills/adsbdb/commit/c2a24e8392493a099edd245c0e893aa816600911)
+ dependencies updated, [3a709dff](https://github.com/mrjackwills/adsbdb/commit/3a709dffc3ade45f1e5b73756d74fd8c63535952), [598bb3a3](https://github.com/mrjackwills/adsbdb/commit/598bb3a3d4acca4ae2ff546659799e08f8a26dab), [8faa4c0f](https://github.com/mrjackwills/adsbdb/commit/8faa4c0f17127c430c6ded8bf2c45319b80558a5), [9ae4031e](https://github.com/mrjackwills/adsbdb/commit/9ae4031e3f7c64a01ba0e8de9815c3ba7d236cd3)
+ Dockerfile version bump, [3ae22eca](https://github.com/mrjackwills/adsbdb/commit/3ae22eca2e9c7e5cc0868b67091c404cc32163d9)
+ GitHub workflow dependencies updated, [200ac036](https://github.com/mrjackwills/adsbdb/commit/200ac036563e84226523db3907586350808946ab), [c7069cb3](https://github.com/mrjackwills/adsbdb/commit/c7069cb31d07b8cd414139f6bbb43d2dede049a8)
+ run.sh updated, [65d3b444](https://github.com/mrjackwills/adsbdb/commit/65d3b444cde632ed99d0c894d7a7eb2b3607ec78)
+ Rust 1.90.0 linting, [7da5c6d2](https://github.com/mrjackwills/adsbdb/commit/7da5c6d257d671a98a47f61342f2ea98cce74813)

### Docs
+ comments updated/added, [44a093d7](https://github.com/mrjackwills/adsbdb/commit/44a093d7da5e72ea77e94658668bbeba670e739c)
+ readme updated, [b381ff6e](https://github.com/mrjackwills/adsbdb/commit/b381ff6ef277d41ca57d06a6273a2641e03536ee)

### Features
+ `/stats` route, lists some basic usage statistics of the `api.adbsbd.com` service. Only the URL of a request is stored, no other details are recorded. Handling an average of 1 million requests a day, all with ease, [72b11ef5](https://github.com/mrjackwills/adsbdb/commit/72b11ef5bdaca48a661413983ae153ff7029cd13), [29eb19b4](https://github.com/mrjackwills/adsbdb/commit/29eb19b46846b5a5c8ab35e30988c29754dda1d1)
+ `/aircraft/random`, `/airline/random`, `/callsign/random`, endpoints added. Get a randomised value at these addresses, [8f78f7c5](https://github.com/mrjackwills/adsbdb/commit/8f78f7c50b333969e543f419c5cfeafeae35f035)
+ see the new [adsbdb.com](https://www.adsbdb.com) website for a more detailed descriptions of all the endpoints.

### Refactors
+ `site` dir removed, new [adsbdb_site](https://www.github.com/mrjackwills/adsbdb_site), now live at [adsbdb.com](https://www.adsbdb.com), [e95b9f17](https://github.com/mrjackwills/adsbdb/commit/e95b9f174f06a99454d4f676f296315b0058d0b5)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.4.4'>v0.4.4</a>
### 2025-08-11

### Chores
+ cognitive_complexity lint ignore, [81a2d81e](https://github.com/mrjackwills/adsbdb/commit/81a2d81eeebfc3c25b19d836e719a0b5182e67f3)
+ Alpine version bump, [0ec96ce3](https://github.com/mrjackwills/adsbdb/commit/0ec96ce308cba6ff28fb9e0edabd502a11539557)
+ run.sh updated, [84dc047f](https://github.com/mrjackwills/adsbdb/commit/84dc047f60e4072b795556b3cf54484a5e1c5109)
+ _typos.toml updated, [f1de091b](https://github.com/mrjackwills/adsbdb/commit/f1de091b023939507a1459edf835bcdf89e6d7dd)
+ dependencies updated, [84eb9d91](https://github.com/mrjackwills/adsbdb/commit/84eb9d91dc78a8eb17f9d08cdf77d8200584b9a1)
+ dependencies updated, [0094ff77](https://github.com/mrjackwills/adsbdb/commit/0094ff77ccf51315a979b0125e1838196ae2f7d3)
+ Rust 1.89.0 linting, [dcbe6bbc](https://github.com/mrjackwills/adsbdb/commit/dcbe6bbc2122edf124c4c8326168841009efa11f)
+ .devcontainer updated, [9c010025](https://github.com/mrjackwills/adsbdb/commit/9c0100258d99c6d51ea49ad2fcae8e1f233aac7e)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.4.3'>v0.4.3</a>
### 2025-05-21

### Chores
+ .devcontainer updated, [e18b8d24](https://github.com/mrjackwills/adsbdb/commit/e18b8d2402765a28bf943743bb084c4e7306f265)
+ dependencies updated, [6f62c302](https://github.com/mrjackwills/adsbdb/commit/6f62c302aece6c99990c396b4bef14c963328e63), [83898caf](https://github.com/mrjackwills/adsbdb/commit/83898cafc089cd7b92605ece8e10c83a25b63081)
+ run.sh updated, [6912c600](https://github.com/mrjackwills/adsbdb/commit/6912c600c65d5abc1fa232f5e5cc274d2ef64cfa)

### Fixes
+ postgres migrations & port, [0993fa66](https://github.com/mrjackwills/adsbdb/commit/0993fa66c3970fc23b9c7ec4fb4755b9cb696cde)

### Refactors
+ LazyStatic api version, [79d94493](https://github.com/mrjackwills/adsbdb/commit/79d944936b680e747f74efebdfbc9ef9420767ae)
+ dead code removed, [d13c2922](https://github.com/mrjackwills/adsbdb/commit/d13c292227613d7a091dfc9d71a336fa0798c67d)
+ use ApiRoutes struct, [2fda1483](https://github.com/mrjackwills/adsbdb/commit/2fda148387f4253f33b13a45f291419bf3846bbb)

### Tests
+ tests updated with new flightroute data, [36d47d47](https://github.com/mrjackwills/adsbdb/commit/36d47d479cfc5b7fcbaa4265e04e87bac7c76294), [bb04dd5d](https://github.com/mrjackwills/adsbdb/commit/bb04dd5d4515463a3d73bbe6b6db78316e3f4a69)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.4.2'>v0.4.2</a>
### 2025-04-11

### Chores
+ dependencies updated, [8ac971c1](https://github.com/mrjackwills/adsbdb/commit/8ac971c1a1fa3bd647c72a776e4aa85c9fd59523)
+ dockerfile dependency fix, [05a1978a](https://github.com/mrjackwills/adsbdb/commit/05a1978abaca35158077cb3a279a97959d5f5cdb)
+ Rust 1.86.0 linting, [5ade07ad](https://github.com/mrjackwills/adsbdb/commit/5ade07ad47d0a1acd96b9feed9f2c3e7dc37955b)
+ .devcontainer updated, [89878dd7](https://github.com/mrjackwills/adsbdb/commit/89878dd7a89ea14bc953e7763c2c4e28280ad171)
+ update api.Dockerfile, use ubuntu 24.04, [ff861325](https://github.com/mrjackwills/adsbdb/commit/ff8613259a36dad475d15a2fe08102ad2a9c10d0)

### Docs
+ README.md updated, [bb625d56](https://github.com/mrjackwills/adsbdb/commit/bb625d5680f31ff07bc539980c4d5dc36a96e421)

### Features
+ create_release.sh build containers, [7e2f6c05](https://github.com/mrjackwills/adsbdb/commit/7e2f6c05853079411ef4a3e030bf1146b1c3a6a1)
+ Rust 2024 edition, [d3d4809a](https://github.com/mrjackwills/adsbdb/commit/d3d4809abee579da4f07b733d6450513f5396e11)

### Fixes
+ startup information typo, [2cb5f3b6](https://github.com/mrjackwills/adsbdb/commit/2cb5f3b66c27380cc905f42a1bf3fb597808d0c7)

### Refactors
+ postgres migrations, [257c0768](https://github.com/mrjackwills/adsbdb/commit/257c07686ea055608af83a720f5b743538f65807)
+ extract flightroute, [be9b4bf0](https://github.com/mrjackwills/adsbdb/commit/be9b4bf0a5ff761d14238d619be2df2bd3ee2804)
+ scraper, use message bus instead of `Arc<Mutex<T>>`, [74ebb8be](https://github.com/mrjackwills/adsbdb/commit/74ebb8be155dff961f8ca09b79845c9417423bef)
+ dead code removed, [a5bb7f9f](https://github.com/mrjackwills/adsbdb/commit/a5bb7f9f5c8493b0de38705503b5e1fcb3e2a1f6)
+ renaming & dead code removed, [2d7e2f78](https://github.com/mrjackwills/adsbdb/commit/2d7e2f781732c91dcfdb16294af9606cf2ad2a62)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.4.1'>v0.4.1</a>
### 2025-01-17

### Chores
+ create_release v0.6.2, [bb95aa41](https://github.com/mrjackwills/adsbdb/commit/bb95aa414df9630fe52578fbd86554d4e6476094)
 
 ### Docs
+ readme & site updated, [ef827790](https://github.com/mrjackwills/adsbdb/commit/ef827790c9885258edb89e060f1ede6b634b191b)

### Fixes
+ change update routes from POST to PATCH, [52b7c9d3](https://github.com/mrjackwills/adsbdb/commit/52b7c9d36c3e6621a81dfd00eb4102afa2457b7f)
+ aircraft update route allow `Registered Owner Flag Code` to be null, [653a1d78](https://github.com/mrjackwills/adsbdb/commit/653a1d78e134a0d3c7e9ff693bd3c91eded35478)

### Refactors
+ combine allow_update and argon_hash environmental variables, [8c226751](https://github.com/mrjackwills/adsbdb/commit/8c226751f2cdb9f404764c2ed9a8a4bbceddf8b3)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.4.0'>v0.4.0</a>
### 2025-01-16

### Chores
+ Docker container dependencies updated, [a49a02bd](https://github.com/mrjackwills/adsbdb/commit/a49a02bd2761445c4faa053911961b9547a6358c)
+ dependencies updated, [2faab418](https://github.com/mrjackwills/adsbdb/commit/2faab418ccc1fa2e931115b6379414f1650b10c2), [05320923](https://github.com/mrjackwills/adsbdb/commit/05320923e115eecfba971f34d065129e4d1d4abb)

### Docs
+ update README.md and site, [5ac06dd1](https://github.com/mrjackwills/adsbdb/commit/5ac06dd1bf9f7d65ca43f85e066196753748bd5a), [fc35a0fb](https://github.com/mrjackwills/adsbdb/commit/fc35a0fb5edc835626be0b9b0cea249dc53e0232)

### Features
+ Update POST endpoints, [646e42c2](https://github.com/mrjackwills/adsbdb/commit/646e42c23d7ae9f8c72402f53c5be8ba3e000e60)

With the correct Authorization header, and when the features is enabled via environmental variables, the `/aircraft` and `/callsign` routes can accept
a POST request which will update their respective entries. 

### Fixes
+ Increase api Docker memory limit, [e36915ec](https://github.com/mrjackwills/adsbdb/commit/e36915ecf467db1d972d7f98a0875e595ae615c9)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.6'>v0.3.6</a>
### 2024-12-03

### Chores
+ dependencies updated, [eaa1ea3e](https://github.com/mrjackwills/adsbdb/commit/eaa1ea3efc4ba014de3693293b61f0a1d7f807cf)
+ Rust 1.83 linting, [f2e150e6](https://github.com/mrjackwills/adsbdb/commit/f2e150e6a0cc1370f124164783357dd89f92f5df)

### Features
+ spawn in main.rs, [35565294](https://github.com/mrjackwills/adsbdb/commit/355652945d952087c3b2fc82738221babd86a867)

### Fixes
+ increase redis container memory limit, [ 0f46369f8b6a20493b18aa890575b82f55a5d226]

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.5'>v0.3.5</a>
### 2024-10-22

### Chores
+ .devcontainer update, [d71b6973](https://github.com/mrjackwills/adsbdb/commit/d71b6973d4df55052dd15c27755888809381a3ad)
+ create_release.sh updated, [9cf12fb8](https://github.com/mrjackwills/adsbdb/commit/9cf12fb8d92c932462d86b10b298fe04f506b584)
+ dependencies updated, [05c95507](https://github.com/mrjackwills/adsbdb/commit/05c955070b67ef593559ae458dd69e9cb39a41e6), [9c677e5a](https://github.com/mrjackwills/adsbdb/commit/9c677e5aac93c61d35b60c04fd9232f6316da544), [d25b53f1](https://github.com/mrjackwills/adsbdb/commit/d25b53f1134c6dcbd3f31dc7871bf63cebec92ef)
+ create_release version bump, [c9ba8644](https://github.com/mrjackwills/adsbdb/commit/c9ba8644100250aefee038b2853e725309e4e4d8)

### Features
+ use `S!` macro, [34cd4064](https://github.com/mrjackwills/adsbdb/commit/34cd4064f658c4d4c16367070a5253c30c659d58), [44d873b3](https://github.com/mrjackwills/adsbdb/commit/44d873b30c0a1ded116640a991963a46090acdd1)

### Fixes
+ remove postgres connection timeout options, [dda709a1](https://github.com/mrjackwills/adsbdb/commit/dda709a1e936712eba18a5140af31f80ac6cec11)

### Refactors
+ use turbofish with redis expire, [ee370b26](https://github.com/mrjackwills/adsbdb/commit/ee370b261a0b7aeab4b296522326851f4b425518)

### Reverts
+ switch back from expect lint to allow lint, [10ee38c4](https://github.com/mrjackwills/adsbdb/commit/10ee38c450a0a7e2cfcc7be672e937a236ae28d4), [561cd4cf](https://github.com/mrjackwills/adsbdb/commit/561cd4cfbef43b71a98ca4e3a931560503bbc6a9) [856b947e](https://github.com/mrjackwills/adsbdb/commit/856b947e73084767bb228380ac6e250643e5f861)


# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.4'>v0.3.4</a>
### 2024-09-06

### Chores
+ .devcontainer updated, [0cc17a6d](https://github.com/mrjackwills/adsbdb/commit/0cc17a6dd2b6bb8197a6c3a0c9987453b4297cf4), [5a466628](https://github.com/mrjackwills/adsbdb/commit/5a466628df116cd32283142fb9b2a8a3c962728d)
+ dependencies updated, [8d6bfeff](https://github.com/mrjackwills/adsbdb/commit/8d6bfeff68b538d63ab8dcb55172d28683f74e22), [81737cc4](https://github.com/mrjackwills/adsbdb/commit/81737cc45b659973077590cd3d237e078350431d)
+ use expect, instead of allow, for unused lint, [ff818d3e](https://github.com/mrjackwills/adsbdb/commit/ff818d3e3b4e8a8039f45d981decb1b1c1241d9b)
+ fred.rs never type return, [3338a6cc](https://github.com/mrjackwills/adsbdb/commit/3338a6cc0f65d30ea5539cf740f7038936b24485)

### Docs
+ README.md updated, [2f0b0755](https://github.com/mrjackwills/adsbdb/commit/2f0b0755c961608e0d1f00e2e3bb47befa81e6ac)

### Fixes
+ health_api.sh updated, [70af303a](https://github.com/mrjackwills/adsbdb/commit/70af303ab0eebb598fb7b361bd49fb241d15cc83)
+ Dockerfile commands change case, [ecaab209](https://github.com/mrjackwills/adsbdb/commit/ecaab2095f0d4314161b00cbba35eaa58ae0036e)

### Refactors
+ replace OnceCell with std::sync::LazyLock, [94308fb3](https://github.com/mrjackwills/adsbdb/commit/94308fb383e68dfb1e47f2d1cdaa9d9d0e375ae9)
+ Healthchecks updated, [a852f6cb](https://github.com/mrjackwills/adsbdb/commit/a852f6cb51215aba4e8558d1d58df0270ba3ca38)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.3'>v0.3.3</a>
### 2024-07-25

### Chores
+ dependencies updated, [9181e70e](https://github.com/mrjackwills/adsbdb/commit/9181e70e8f2675e427fddf0587119f5445baa59d)
+ .devcontainer updated, [057a49ce](https://github.com/mrjackwills/adsbdb/commit/057a49ce704d4168955fdcf9e2e65131669df741)

### Fixes
+ connect to postgres using `new_without_pgpass()`, [78736e69](https://github.com/mrjackwills/adsbdb/commit/78736e692de7d704d5424543b2c73f02ef20a1e3)
+ run.sh, [0a8c13ad](https://github.com/mrjackwills/adsbdb/commit/0a8c13ad672d085491f4bebe42751a1e260dd925)

### Refactors
+ dead code removed, [4062f4ae](https://github.com/mrjackwills/adsbdb/commit/4062f4ae8a17ebd5e3d0c1b44ff203fbf7f7c09d)
+ switch from tabs to spaces in SQL queries, [fb857062](https://github.com/mrjackwills/adsbdb/commit/fb85706230173c0081f8af35a9a89f0c9e931ee2)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.2'>v0.3.2</a>
### 2024-06-17

### Chores
+ docker alpine bump, [2d9901f3](https://github.com/mrjackwills/adsbdb/commit/2d9901f3b1f15e87890eb178197073dbaf1f89b3)
+ dependencies updated, [39fa0459](https://github.com/mrjackwills/adsbdb/commit/39fa04595f37d00a9f23b459544a3beafd944a19), [eb3f9940](https://github.com/mrjackwills/adsbdb/commit/eb3f99404b487d5d494384b855afd4e9696795bd)
+ run.sh updated, [73262ac4](https://github.com/mrjackwills/adsbdb/commit/73262ac4f2af37579182d2cb691093364573a25a)

### Fixes
+ sql init, [c6ed9767](https://github.com/mrjackwills/adsbdb/commit/c6ed9767354c55d7fd83e57719be962689f4d267)
+ change docker-compose directory locations, [8fa49f05](https://github.com/mrjackwills/adsbdb/commit/8fa49f0594e3ef15e3b837f37ca8e09e26959241)
+ move styles into index.css, [9a74305a](https://github.com/mrjackwills/adsbdb/commit/9a74305ad0730977566e1e085474e0ef9e37be0f)

### Refactors
+ dead code removed, [f93fad89](https://github.com/mrjackwills/adsbdb/commit/f93fad8911b60555488f62b03f80cfdc14f43d1e), [8d0567da](https://github.com/mrjackwills/adsbdb/commit/8d0567da9da9a0c1df2be2c4d5b920bcfdd068cf)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.1'>v0.3.1</a>
### 2024-05-07

### Chores
+ dependencies updated, [31c7a498](https://github.com/mrjackwills/adsbdb/commit/31c7a498cd0468340ffc387b77cff06f5953c0bf), [83f819b9](https://github.com/mrjackwills/adsbdb/commit/83f819b9cd751ffd20039b2e58a912b1e6c6b96e), [da394df9](https://github.com/mrjackwills/adsbdb/commit/da394df9908a1dc124cb228de14111ad4c9a851b), [f0f604d6](https://github.com/mrjackwills/adsbdb/commit/f0f604d6f418eaca2fdeefddd38ce2c3c9a7473a)
+ .devcontainer use Ubuntu, [cbbd5540](https://github.com/mrjackwills/adsbdb/commit/cbbd5540409141f12759d0ae95e474a635f42073)

### Fixes
+ only print ratelimit details if % UPPER_LIMIT, [8d51bbe7](https://github.com/mrjackwills/adsbdb/commit/8d51bbe73026fac1a234e5d3a57015d2eae990a5)
+ site random callsign fix, [838f9a94](https://github.com/mrjackwills/adsbdb/commit/838f9a94a7d3bdf34ff42eda4f2a0211d20f79e1)

### Tests
+ dependency change for redis method, [7d67aaba](https://github.com/mrjackwills/adsbdb/commit/7d67aaba6093a0eda1ac34562776f51decea8756)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.3.0'>v0.3.0</a>
### 2024-04-10

### Chores
+ docker-compose version removed, [cb3f8ece](https://github.com/mrjackwills/adsbdb/commit/cb3f8ece38daa8fff6b8f1fb7004f104f2cd920a)
+ dependencies updated, [40421977](https://github.com/mrjackwills/adsbdb/commit/40421977e9804241806721e53cabe96b777d5a09)

### Features
+ use mimalloc, [f3eef71e](https://github.com/mrjackwills/adsbdb/commit/f3eef71e4a9d960f6328ca9a840a3aec9abbcc1f)
+ website updated, [a84bc022](https://github.com/mrjackwills/adsbdb/commit/a84bc0221ffafa1993de41c4b87e3f1adbe349bf)

### Fixes
+ site html typo, [ed014518](https://github.com/mrjackwills/adsbdb/commit/ed01451803bce87014ba41540853884570154660)
+ *Breaking Change* `registered_owner_operator_flag_code` is now an `Option<String>`, this was necessary due to the new data insertions as detailed below, [55da40f8](https://github.com/mrjackwills/adsbdb/commit/55da40f831ddeeab1fa1ebb9c1d9afd918fffd00)

**New Aircraft**

The number of aircraft that adsbdb contains has been expanded from 191872 to 414002, an increase of 222130. This can be broken down by country of origin to;

17 Switzerland, 25 Netherlands, 31 Singapore, 55 Isle of Man, 227 Ireland, 265 France, 840 China, 12335 Australia, 14388 United Kingdom, 18011 Canada, and 173358 United States of America. There is also an insertion of 2578 from miscellaneous sources.

The vast majority of this data comes from the publish Civil Aircraft Registries of the respective countries. However not all data from these registries is included, either due to missing data fields, or in the case of mainly the American and Canadian registries, typos – far too many typos to try to correct. 

**Flight route & other data**

The flight routes coverage has also been improved, from 171907 to 250892, an increase of 78985. To supplement this, 381 airlines and 25 airports have also been inserted.

If you are aware of any more aircraft registries available for download, or find any errors that will have undoubtedly snuck in, please feel free to report them to the [GitHub Issues](https://github.com/mrjackwills/adsbdb/issues) page

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.9'>v0.2.9</a>
### 2024-02-16

### Chores
+ dependencies updated, [07b38338](https://github.com/mrjackwills/adsbdb/commit/07b38338c9223f9a6fe379dc0d946724b95cdf16)
+ create_release v0.5.5, [4711e657](https://github.com/mrjackwills/adsbdb/commit/4711e65788641d926f241bc217154a74539d96ee)

### Features
+ store cache in redis hash, [5b60a49d](https://github.com/mrjackwills/adsbdb/commit/5b60a49d052af71000eac01e3b1f0acab000b43d)
+ display package name & version at application start, [b421f1e8](https://github.com/mrjackwills/adsbdb/commit/b421f1e8ef502197c31d66ab332fd44036461edc)

### Refactors
+ use &ApplicationState, [00b02733](https://github.com/mrjackwills/adsbdb/commit/00b02733acf90da791e6994739c7b9b9946015d5)
+ sql queries formatted, [131570df](https://github.com/mrjackwills/adsbdb/commit/131570df01eab1d9129fd2e6c4b4b501529f42e6)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.8'>v0.2.8</a>
### 2024-02-09

### Chores
+ create_release v0.5.2, [9915bb74](https://github.com/mrjackwills/adsbdb/commit/9915bb745e39b6fc3d51f2875677d8bb284f96d5)
+ run.sh v0.2.0, [960854b2](https://github.com/mrjackwills/adsbdb/commit/960854b2119ef8d264facb5a259de5202bcb148a)
+ .devcontainer updated, [51bf7c33](https://github.com/mrjackwills/adsbdb/commit/51bf7c33859a8bac38579f5208391e07ae7175c6), [a5407118](https://github.com/mrjackwills/adsbdb/commit/a5407118d6e45afd6165a4a8ec2858c04d436e96)
+ dependencies updated, [b16951bd](https://github.com/mrjackwills/adsbdb/commit/b16951bdfb566a3120899e66ecb7f1a3e3003bda), [e1254ad3](https://github.com/mrjackwills/adsbdb/commit/e1254ad31e431cd2485871c58e8e7c2314f4ac77), [dc9db787](https://github.com/mrjackwills/adsbdb/commit/dc9db787e0731d5c7db66b9a512df3f6cad5a1dd), [1427c472](https://github.com/mrjackwills/adsbdb/commit/1427c4722173e5cece9b18a39229c93198166698)

### Features
+ change redis client to Fred, [df40d994](https://github.com/mrjackwills/adsbdb/commit/df40d99430fbfc9a8610f56496bc23ab57064365)
+ matrix cross platform GitHub build, [eb7daedf](https://github.com/mrjackwills/adsbdb/commit/eb7daedf0197d09771f5a5814805ce9c7338ca22)

### Fixes
+ create_release sqlx prepare, [65d23c4f](https://github.com/mrjackwills/adsbdb/commit/65d23c4f203f72f9c0e5c8d67bad171c007b071e)
+ rate limit, closes [#5](https://github.com/mrjackwills/adsbdb/issues/5), [7eb709ad](https://github.com/mrjackwills/adsbdb/commit/7eb709ad18511197ff4c534b88d68e1e48b59ca1)

### Refactors
+ sql files linted, [e51cfceb](https://github.com/mrjackwills/adsbdb/commit/e51cfceb3d11ba7d5f1e00865ddde92109c649d3)
+ DockerFiles cleaned up, [77dc017b](https://github.com/mrjackwills/adsbdb/commit/77dc017b9c490e13e3fd0a1254f40c307c09aa13)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.7'>v0.2.7</a>
### 2024-01-05

### Chores
+ .devcontainer updated, [9f65dd57](https://github.com/mrjackwills/adsbdb/commit/9f65dd57d285488ec0454dfdc979f09c2e9edc8c), [a6553e96](https://github.com/mrjackwills/adsbdb/commit/a6553e96e19845498df86d91ea98db006775b264)
+ Alpine version bump, [218e6e5a](https://github.com/mrjackwills/adsbdb/commit/218e6e5ac48436252d27222d1c1983cb0a027de7)
+ dependencies updated, [4f6bb126](https://github.com/mrjackwills/adsbdb/commit/4f6bb1266eaa4c8717e94d64d6c4705d83adcb07), [b242e2d4](https://github.com/mrjackwills/adsbdb/commit/b242e2d4ef23d72245d1e09b38790727ec3a09bd), [ca177102](https://github.com/mrjackwills/adsbdb/commit/ca17710265bb45714655cfee8c6df631ca6d994d)
+ file linting, [815cde77](https://github.com/mrjackwills/adsbdb/commit/815cde77e5bbc56421e3cf3bb7a63a9c0f8c6882)
+ Rust 1.75.0 linting, [83a68787](https://github.com/mrjackwills/adsbdb/commit/83a687872c3069cd1364aadbf88f3b9b8d45d57f)

### Features
+ run.sh v0.1.0, [fbdd1a94](https://github.com/mrjackwills/adsbdb/commit/fbdd1a9423772b27a53d1d35c5b479f180dd3818)

### Fixes
+ ApiError import/export, [0400ab66](https://github.com/mrjackwills/adsbdb/commit/0400ab66f8f877658830b57d85664415f4b649b3)
+ .gitattributes(?), [b238df27](https://github.com/mrjackwills/adsbdb/commit/b238df27d297b11254ce5a419225cae89c9c307d)
+ redis dependency updates, [e6da9e0a](https://github.com/mrjackwills/adsbdb/commit/e6da9e0a0a60862ee0eaba3f929da320792bcd82)
+ scraping error message more detail, [a3a1263f](https://github.com/mrjackwills/adsbdb/commit/a3a1263f32a9afded8fc27d93779823d91549dd2)

### Refactors
+ dead code removed & re-ordered, [9d6d51bb](https://github.com/mrjackwills/adsbdb/commit/9d6d51bb5473d1752dd24b516772caca968f0d6a)

### Reverts
+ graceful shutdown re-introduced, [2fa3c1cc](https://github.com/mrjackwills/adsbdb/commit/2fa3c1cc95b553197954a989e3e6f7a26115c90e)

### Tests
+ ratelimit tests improvement, [cbd7bb78](https://github.com/mrjackwills/adsbdb/commit/cbd7bb78b24711cf4c004b4679ed9d9599ca38fd)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.6'>v0.2.6</a>
### 2023-11-28

### Chores
+ dependencies update, lints into Cargo.toml, [ce5b724a](https://github.com/mrjackwills/adsbdb/commit/ce5b724aa2f2623c3503515eaac8e5e3757e4713), [26688650](https://github.com/mrjackwills/adsbdb/commit/266886505783ab6ceec1a2ac1dd7b5aecdb588ec)
+ update PostgreSQL to v16, [bd409cde](https://github.com/mrjackwills/adsbdb/commit/bd409cde79e78e068e1f15a73ae04ec57b16b8bb), [1519d731](https://github.com/mrjackwills/adsbdb/commit/1519d7319ec7c2eed3fece726507a69311747e76)
+ update axum to 0.7, [a9772d25](https://github.com/mrjackwills/adsbdb/commit/a9772d253b77f9b687b207afda85f5306158cd1e), [c4232dd6](https://github.com/mrjackwills/adsbdb/commit/c4232dd640d67682b5d332854752b78b6a3ea75b)
+ .devcontainer updated, [101da4d3](https://github.com/mrjackwills/adsbdb/commit/101da4d3fc8829b49d339091840a30099ce17e7d), [abcc5d0b](https://github.com/mrjackwills/adsbdb/commit/abcc5d0bc5ece7865d46cc41d6999212083bb8ab), [2cb95992](https://github.com/mrjackwills/adsbdb/commit/2cb9599205f1852b7203b285e0faadc5f42bba02)
+ Rust 1.73 linting, [f84617fb](https://github.com/mrjackwills/adsbdb/commit/f84617fb22d97dc44966f97cfbfc84ef85036ba2)
+ dependencies updated, [c7ab1ecb](https://github.com/mrjackwills/adsbdb/commit/c7ab1ecb0e54dc077bf1999e505a5625efe70fb7), [3c714e59](https://github.com/mrjackwills/adsbdb/commit/3c714e59f80cc01a2917bdc7b605c417736a716d)
+ adsbdb.com site updated, [5e6b74af](https://github.com/mrjackwills/adsbdb/commit/5e6b74af34e4a3adfffb7ab7c66c1ca251bc6146)

### Features
+ ApplicationState placed into an Arc, [47287de8](https://github.com/mrjackwills/adsbdb/commit/47287de8703e0bb9386a90dd7d9f7d82bb05f208)
+ Track scrapers in a hashmap, [88cca3b0](https://github.com/mrjackwills/adsbdb/commit/88cca3b0274b4b53d8cd63d130c3dc34994d4437)
+ ModelAirline & ModelFlightroue use PgPool instead of transaction, [ddf06c08](https://github.com/mrjackwills/adsbdb/commit/ddf06c08427fd4184af94fdf27842e8ea914d8dc)
+ &String -> &str, [c3eef0d9](https://github.com/mrjackwills/adsbdb/commit/c3eef0d9236472b240e03900dd5005e1a66fd2ac)

### Fixes
+ ModelFlightRoute function call, [980fde0d](https://github.com/mrjackwills/adsbdb/commit/980fde0ddbe1fbaa829aebcd7aaed5350d16a82f)
+ ratelimit attempted fix, [51fdf569](https://github.com/mrjackwills/adsbdb/commit/51fdf56994ae0288ccad2d532397ae5654aee507)

### Refactors
+ redis_to_serde tracing, [0a520636](https://github.com/mrjackwills/adsbdb/commit/0a52063688e02fc7ff477718fed83c1eaff53e3f)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.5'>v0.2.5</a>
### 2023-08-26

### Chores
+ Rust 1.72.0 linting, [459d3c56](https://github.com/mrjackwills/adsbdb/commit/459d3c5632496c954622107f6f1845e4da9545a0)
+ dev container psql install, .docker/config delete, [b9dc0b89](https://github.com/mrjackwills/adsbdb/commit/b9dc0b893f5054d0c5313de75eaf5553ef6ccada), [9c32aaf4](https://github.com/mrjackwills/adsbdb/commit/9c32aaf419f76917c9d8050252e0519f716e4695)
+ dependencies updated, [9773f097](https://github.com/mrjackwills/adsbdb/commit/9773f097097b47636d697ef44941a8c43c034d61), [05f522fb](https://github.com/mrjackwills/adsbdb/commit/05f522fbf1b5fdedabb25a8e8e32d968ec635cde)

### Fixes
+ correctly copy .sqlx files into container, [6e76d617](https://github.com/mrjackwills/adsbdb/commit/6e76d6176336ba69527b0dbb146b8ec3711f699d)

### Test
+ scraped transaction callsign change, [22c67fc7](https://github.com/mrjackwills/adsbdb/commit/22c67fc71e08548fe3929214bfc67fb09825c19b)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.4'>v0.2.4</a>
### 2023-07-29

### Chores
+ create_release 0.3.0, [0942f4b0](https://github.com/mrjackwills/adsbdb/commit/0942f4b0fe3fa83a7b0f6b70476f61f571b508cf)
+ dependencies updated, [65a1ce2d](https://github.com/mrjackwills/adsbdb/commit/65a1ce2d4d024e1292bc627b80d38ed1bf28f61f)

### Features
+ rate limits increased, lower: 120 -> 512, upper: 240 -> 1024, [49af6b29](https://github.com/mrjackwills/adsbdb/commit/49af6b2970f88e0b097e90e76aa4598bab0e0df8)
+ sqlx logging based on env level, [e7d25648](https://github.com/mrjackwills/adsbdb/commit/e7d256488d78670bd999e5be0fdadd859e4912c1)

### Fixes
+ copy sqlx prepared files into api.Dockerfile, [9ed3944c](https://github.com/mrjackwills/adsbdb/commit/9ed3944cd8a35e65b86696844db079d562b77669)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.3'>v0.2.3</a>
### 2023-06-11

### Chores
+ dependencies updated, [109c7a72](https://github.com/mrjackwills/adsbdb/commit/109c7a72ef21652b3269fd3a86c0d5842c3ebf70), [66eee54e](https://github.com/mrjackwills/adsbdb/commit/66eee54ede84af8cd0a5e18ae9c51186ebb3a724), [88fd8d74](https://github.com/mrjackwills/adsbdb/commit/88fd8d7447d67c7eae879722c4669cf1032240f9), [c827db21](https://github.com/mrjackwills/adsbdb/commit/c827db21e6375e964e9e39dfa48fced6964bdc27), [e94098e4](https://github.com/mrjackwills/adsbdb/commit/e94098e48cd5bafbf8b4fef93b06d52a65f4033e), [fcec134f](https://github.com/mrjackwills/adsbdb/commit/fcec134f6e05ddee4accfd7ead4e2c608e646c00)
+ Dockerfiles Alpine bump to 3.18, [4f55f7c6](https://github.com/mrjackwills/adsbdb/commit/4f55f7c63ce0fec02aacc6b18bcfc0a80bec2f2b)
+ sqlx prepare, [6057dce2](https://github.com/mrjackwills/adsbdb/commit/6057dce2c6a9fce7b5d3df72f907a1cd4d95f2fa), [e8139a9d](https://github.com/mrjackwills/adsbdb/commit/e8139a9da2d344211a73e8cdf46703c453d940c4), [e355807c](https://github.com/mrjackwills/adsbdb/commit/e355807c706cc807c61d82c8ddeb14039911d74f)

### Docs
+ CONTRIBUTING.md added, [676d06f6](https://github.com/mrjackwills/adsbdb/commit/676d06f6a7a1766b58d1b2bbd9f240afc0726956)
+ GitHub data issue add source, [4ae44c25](https://github.com/mrjackwills/adsbdb/commit/4ae44c25716a29eb81e02c2142e4ac5fffa87f29)

### Features
+ `define_routes` macro, [8daf8585](https://github.com/mrjackwills/adsbdb/commit/8daf85854e49784294580f961ae0b9ae47444d44)
+ `sleep` macro, [21f1b81a](https://github.com/mrjackwills/adsbdb/commit/21f1b81a2a02cbc8a170c52d4a7b3961ec067642)
+ `unit_struct` & `from_request_parts` macros, [61e2391c](https://github.com/mrjackwills/adsbdb/commit/61e2391c59ed36870b8aaa2640002db6b2024bc2), [6e52dc26](https://github.com/mrjackwills/adsbdb/commit/6e52dc267bb06fc96341d73662ccff6dfb8a445e)
+ app_error internal! macro, [c3f49717](https://github.com/mrjackwills/adsbdb/commit/c3f497171b387c36a26429e100c0e2113124fd3a)
+ create_release prepare sqlx, [f05b6b15](https://github.com/mrjackwills/adsbdb/commit/f05b6b15ee87c4e391bbf9758361d495e69415af)
+ devcontainer install sqlx-cli, [1403434d](https://github.com/mrjackwills/adsbdb/commit/1403434d1f0e36452ba9f3f4d8b6923b06eb5225)
+ from_request_parts macro, [c5a5e2e6](https://github.com/mrjackwills/adsbdb/commit/c5a5e2e6c49b4f40510099ae6a4815ce9e46f41b)
+ ModelAirport use macro, [c9d01503](https://github.com/mrjackwills/adsbdb/commit/c9d01503c5d18a20eb25cd7cf45b97cf3f128e68)
+ ModelAircraft use macros, [ab72f2eb](https://github.com/mrjackwills/adsbdb/commit/ab72f2eba49d768f9ef998cadd12cb1f91b895e6)
+ ModelAirline use macro, [6619fe9b](https://github.com/mrjackwills/adsbdb/commit/6619fe9b4638d5d81e35a105092e1780b371164f)
+ ModelAirport query improved, [b9d603c8](https://github.com/mrjackwills/adsbdb/commit/b9d603c85d856cb2b80cf02283e677872e59224a)
+ ModelFlightroute, use JOINS rather than subqueries, [3d31ec2a](https://github.com/mrjackwills/adsbdb/commit/3d31ec2a7bef3398d6b35352c3a43a09dc01bf84)

### Fixes
+ GitHub workflow use regex for semver tag, [de759047](https://github.com/mrjackwills/adsbdb/commit/de75904774749346af87b73e5eae0234c61b368a)
+ nursery redis drop lint, [535f1eee](https://github.com/mrjackwills/adsbdb/commit/535f1eee02bca5df9387803fc7bb64eede04e630)

### Refactors
+ dead code removed, [91a4a404](https://github.com/mrjackwills/adsbdb/commit/91a4a4043c0da7d0c68c132e6442e144aa30daf8)
+ methods renamed, [16337e76](https://github.com/mrjackwills/adsbdb/commit/16337e76f140731c953f35fa71239fcb740803ff), [23686cec](https://github.com/mrjackwills/adsbdb/commit/23686cecbe8eef8a6e702176098ee7faf187cf98)
+ ModelFlightRoute query refactors, and macros, [1c296a1b](https://github.com/mrjackwills/adsbdb/commit/1c296a1b7fed5c9e83bf53501948c4a9ccd1f12f)
+ mods moved, [03606946](https://github.com/mrjackwills/adsbdb/commit/03606946cd0ad159a12dc40692df0d504c4ff4aa)
+ ModelFlightroute sql query into parts, [cb78968b](https://github.com/mrjackwills/adsbdb/commit/cb78968befa521b1589ba4635c89e1c2e9db84ad)
+ ModelFlightroute insert scraped flightroute use macros, [b64c3454](https://github.com/mrjackwills/adsbdb/commit/b64c34549e87f180f399f757a77edb05d4fe3659)

### Reverts
+ .devcontainer sparse protocol now default, [430ce92b](https://github.com/mrjackwills/adsbdb/commit/430ce92bebbc7e856612f80fcef754b507f2d426)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.2'>v0.2.2</a>
### 2023-03-13

### Chores
+ dependencies updated, [ac52eb8d](https://github.com/mrjackwills/adsbdb/commit/ac52eb8deb75c18a04ac13a8ba216b4df6ea84d8)
+ devcontainer use sparse protocol index, [9e167c5f](https://github.com/mrjackwills/adsbdb/commit/9e167c5fc830e0f2be312c027a5b235c73cb59e3)
+ Rust 1.68.0 linting, [13352ff0](https://github.com/mrjackwills/adsbdb/commit/13352ff02bf9cab87c50c31f072c4a928f455120)

### Fixes
+ LIMIT 1 in sql queries, [9caa5824](https://github.com/mrjackwills/adsbdb/commit/9caa5824015616f954fff8d9ab6120b0d78cfed7)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.1'>v0.2.1</a>
### 2023-03-05

### Chores
+ dependencies updated, [765c1c7b](https://github.com/mrjackwills/adsbdb/commit/765c1c7b91da0f83ef5e739ef8fbb34047e71730), [fccf173d](https://github.com/mrjackwills/adsbdb/commit/fccf173daedf96d787a0d99decc9667a3485404f)

### Docs
+ readme updated, [1cb02ed8](https://github.com/mrjackwills/adsbdb/commit/1cb02ed8aec427ec649c3a94ab6b3d82ed0a7b4e)

### Features
+ flightroute::_get() now just return an Option, [6fa60c20](https://github.com/mrjackwills/adsbdb/commit/6fa60c204c29e1dd5c32b21b818ec139f75a74dc)
+ `_typos.toml` added, [ddb63313](https://github.com/mrjackwills/adsbdb/commit/ddb633130ed63e8bb4be388d809f91821028ca45)

### Fixes
+ postgres.Dockerfile typo, [6da6fd4f](https://github.com/mrjackwills/adsbdb/commit/6da6fd4f40200f2a47206831711f7ec2623b5463), [944c5312](https://github.com/mrjackwills/adsbdb/commit/944c53124a05c389b424090ed2654bba6c287a56)

### Refactors
+ postgreSQL queries use `USING(x)` where appropriate, [5c8adf00](https://github.com/mrjackwills/adsbdb/commit/5c8adf0049b322b1198b9eee55a09c0d3f592fdd), [686a1783](https://github.com/mrjackwills/adsbdb/commit/686a1783292de9875a4c025915bf5958b154aaa3), [9515a416](https://github.com/mrjackwills/adsbdb/commit/9515a4167f4aab84872ae758bbe4b403ef8f7ba7)

### Reverts
+ temporary devcontainer buildkit fix removed, [6c07fa67](https://github.com/mrjackwills/adsbdb/commit/6c07fa675952f2a77a5f570f0ebe07b9c42f9bbb)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.2.0'>v0.2.0</a>
### 2023-02-25

**This release has, potential, Breaking Changes**

### Chores
+ dev container updated, [1ac83bdb](https://github.com/mrjackwills/adsbdb/commit/1ac83bdb561145e101b6b3bc2c27c35471b25b50), [a398c8cc](https://github.com/mrjackwills/adsbdb/commit/a398c8cc09ce4f37520137ae8f91087d55f36efd)
+ create_release updated, [eb8f871d](https://github.com/mrjackwills/adsbdb/commit/eb8f871deba42e035595918c0c492e2ca4f0d156), [ea93d0b6](https://github.com/mrjackwills/adsbdb/commit/ea93d0b6c585d7fe5f0d050822631ad8cad46cb1)
+ dependencies updated, [01204465](https://github.com/mrjackwills/adsbdb/commit/01204465e1a36bbb15cf4d37cdf44398e394449c), [87c9c0e6](https://github.com/mrjackwills/adsbdb/commit/87c9c0e63e2e86027a07b44e031b0e1614950cdb), [a8d138e0](https://github.com/mrjackwills/adsbdb/commit/a8d138e0f2775e96fa4dc6516fa905e3b007446a), [5322f1de](https://github.com/mrjackwills/adsbdb/commit/5322f1de46881984003a83d7d2063ea0172cb3da), [6e83e199](https://github.com/mrjackwills/adsbdb/commit/6e83e199ef4e99773b9d4790c11ff4098fb3abb9), [a4821b9a](https://github.com/mrjackwills/adsbdb/commit/a4821b9ac28c2e563916e40c18aac8900bfc35c9)

### Docs
+ site updated, [3c4bcb49](https://github.com/mrjackwills/adsbdb/commit/3c4bcb49e6f0d23cc7377fcecf399f74d8067b66)
+ various comment typos, [1af07db8](https://github.com/mrjackwills/adsbdb/commit/1af07db8faaeeda55a45b386cebd851193ace79e)
+ site uptime automatically increase, [678bb062](https://github.com/mrjackwills/adsbdb/commit/678bb062895215f6b8de3dcf6bd5e585a3a8db3a)

### Features
**Breaking Changes**
+ Callsigns & Flightroutes are now stored much more efficiently in the database, split, if possible, by IATA/ICAO prefix, and a suffix. This means that when searching for a Flightroute, one can use either the IATA or ICAO callsign.
The callsign response now includes a `callsign_iata` and `callsign_icao` key, as well as an Airline object (see the [README.md](https://github.com/mrjackwills/adsbdb/blob/main/README.md) or [adsbdb.com](https://www.adsbdb.com) for more information). A new `/airline` route is now available, which will search
for Airlines, again based on either `ICAO` or `IATA` airline codes, and will either return an array of Airlines, or a 404 response, [d1f614d3](https://github.com/mrjackwills/adsbdb/commit/d1f614d3b5288dc000aa026a825e6f9f14b06f54)
+ Add an env to disable flightroute & photo scraping, [1024d7f7](https://github.com/mrjackwills/adsbdb/commit/1024d7f7715f97c86a5e0ca40a906633b8f6029a)
+ Dockerfiles updated, build from source, [7c9e4861](https://github.com/mrjackwills/adsbdb/commit/7c9e4861f77191d9cca904dd3c32e8ada8bae294), [2bd3df6d](https://github.com/mrjackwills/adsbdb/commit/2bd3df6d93505cb9132a72b0524946040f56317d)
+ openssl dependency removed, [7870c7d1](https://github.com/mrjackwills/adsbdb/commit/7870c7d19c260906b1f21610a4a09dc9a5a46cad)
+ force exit if database connection error, [d950b39f](https://github.com/mrjackwills/adsbdb/commit/d950b39f0527d0419ff1219c7033ae6782d2cba3)
+ dev postgres run from /dev/shm, auto pg_dump restoration, [c5eb2466](https://github.com/mrjackwills/adsbdb/commit/c5eb2466b67fa45608c8c6356389ab5f91b4aaaf), [ad171abd](https://github.com/mrjackwills/adsbdb/commit/ad171abdb487d1db90635eea866fa11ca0edaeb6)
+ backup use age, [00c9d63d](https://github.com/mrjackwills/adsbdb/commit/00c9d63da8b891fdfb0b6651aef643a1b62ff4b8)

### Fixes
+ increase redis docker memory limit, [a58b6a7e](https://github.com/mrjackwills/adsbdb/commit/a58b6a7eaf219d2ac5c2d0becbd149b4aa1522af), [ce228249](https://github.com/mrjackwills/adsbdb/commit/ce22824918bd56b48d077506d0edffa8dfde5905)

### Refactors
+ Rust 1.67.0 clippy linting, [b3ff5c49](https://github.com/mrjackwills/adsbdb/commit/b3ff5c4965f05ba0eecdb71569dc6908296d16f6)
+ dead code removed, [427bb899](https://github.com/mrjackwills/adsbdb/commit/427bb899439b313ba3df0278f4dbc99f9d324c81)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.1.0'>v0.1.0</a>
### 2023-01-14

**This release has breaking changes in the response Aircraft JSON object**

### Chores
+ dependencies updated, [680af9c7](https://github.com/mrjackwills/adsbdb/commit/680af9c7d94e2bb00b79a3e3e77f4058eeea4977), [227cb14a](https://github.com/mrjackwills/adsbdb/commit/227cb14a1aef740d818654a2dc20a85877e0cf1c)

### Debug
+ ratelimit tracing, [f68df99c](https://github.com/mrjackwills/adsbdb/commit/f68df99caf4bb533afa1daf9439e593de25a8f92)

### Features
**Breaking Change**
+ `n_number` is now `registration`, the api now returns, or attempts to return, a registration for every aircraft, closes [#13](https://github.com/mrjackwills/adsbdb/issues/13). The `/aircraft/x` route now accepts either mode_s hex code or aircraft registration for `x`, [b468fa82](https://github.com/mrjackwills/adsbdb/commit/b468fa824575322e64142ed031b9de158c46fb52)

### Fixes
+ Use a reqwest::Client builder, to enable request timeout, as well as gzip & brotli, [57bd31d9](https://github.com/mrjackwills/adsbdb/commit/57bd31d95501c8ae6b1bc4ca88f92035ce137450)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.19'>v0.0.19</a>
### 2023-01-04

### Chores
+ dependencies updated, [f3c435d0](https://github.com/mrjackwills/adsbdb/commit/f3c435d0c30d6e88dab8ab527f441a734a60d05e), [356650c9](https://github.com/mrjackwills/adsbdb/commit/356650c90a2fe5159a26a90302b9345fc52a6a3e), [97242ae6](https://github.com/mrjackwills/adsbdb/commit/97242ae68b8c6dbe53639485a8c1134ff455e613)

### Refactors
+ put tracing_level into app_env, [4174a24f](https://github.com/mrjackwills/adsbdb/commit/4174a24fbbbd066d8439c06ed01ca65bfde84d0e)
+ ratelimit into separate file, [da31646c](https://github.com/mrjackwills/adsbdb/commit/da31646c204054b0a399dcc7d925184aa8c60f93), [c33449b6](https://github.com/mrjackwills/adsbdb/commit/c33449b69800e29dcfe916cea6d35ea0293df7f6)
+ get_cache simplifying, [b360492f](https://github.com/mrjackwills/adsbdb/commit/b360492ff53b330ddd45ed94a7e36772cbe906d0)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.18'>v0.0.18</a>
### 2022-12-16

### Chores
+ dependencies updated, [b8355f7f](https://github.com/mrjackwills/adsbdb/commit/b8355f7f5b9b362c9a1ace242a8b15a1eebc8121), [16ba8d13](https://github.com/mrjackwills/adsbdb/commit/16ba8d135740c29bcc2c4208fbab6a522fce3bbb), [343f13ec](https://github.com/mrjackwills/adsbdb/commit/343f13ec80b9b9edbb3514b7c8bb0b86f92c3cd4)
+ container alpine version bump, [5652a1b0](https://github.com/mrjackwills/adsbdb/commit/5652a1b0424071885b1ccf4b09db15ceb982a404)

### Features
+ api Dockerfile(s) use ubuntu container, [50d7b760](https://github.com/mrjackwills/adsbdb/commit/50d7b760cf67c6d0c28beee29b78dc9a947dc2ba)
+ rust caching in github action, [30cce60a](https://github.com/mrjackwills/adsbdb/commit/30cce60a2e5cbf6616bf9e649a4cfb3bcfa46e5a)

### Fixes
* lock redis in ratelimit methods, [e8304d30](https://github.com/mrjackwills/adsbdb/commit/e8304d308270bb2c178ffa5315771519f82552bf)

### Refactors
+ ttl turbofish into usize, [432892a9](https://github.com/mrjackwills/adsbdb/commit/432892a90faf15b106ebeae1a4ffd23edbdf8314)
+ Rust 1.66 linting, [873bbb29](https://github.com/mrjackwills/adsbdb/commit/873bbb29118d15a43352606750799422668a0918)

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.17'>v0.0.17</a>
### 2022-11-25

### Chores
+ aggressive linting with rust 1.65.0, [755644bb](https://github.com/mrjackwills/adsbdb/commit/755644bb5fc2f984b87779c1d140117ed77c03b9)
+ dependencies updated, implement axum v0.6 changes, [c7812986](https://github.com/mrjackwills/adsbdb/commit/c781298636cd967df7a21fe302a07a6bf6811cee)
+ postgres upgraded to v15, closes [#7](https://github.com/mrjackwills/adsbdb/issues/7), [a59dfb85](https://github.com/mrjackwills/adsbdb/commit/a59dfb850fe2f01c0deeac27070c08ee2a0e388c)

### Docs
+ readme updated, [43f8f003](https://github.com/mrjackwills/adsbdb/commit/43f8f003114f86a08210cbe6bc9f406ef4f0f692)

### Features
+ use dtolnay/rust-toolchain in github workflow, [10e872b1](https://github.com/mrjackwills/adsbdb/commit/10e872b190c12658e7a9df02832e62445f5cad8e)
+ replace dotenv with dotenvy, [2234f3f8](https://github.com/mrjackwills/adsbdb/commit/2234f3f85c884ef98a4ae29a41e97fd4da42eee8)
+ replace lazy_static with once_cell, [524b3ef0](https://github.com/mrjackwills/adsbdb/commit/524b3ef06184fca94b1ce5d4569d1280f5f21b36)

### Fixes
+ typo Scrapper > Scraper, [d9ff9e3d](https://github.com/mrjackwills/adsbdb/commit/d9ff9e3de546fae58b37e5a546d630930bb013b1)

### Reverts
+ remove Cache<T>, just use Option<T>, [cce579cb](https://github.com/mrjackwills/adsbdb/commit/cce579cb41c4619a6fa109d9d6a40b3ebc9544de)


# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.16'>v0.0.16</a>
### 2022-10-15

### Chores
+ create_release.sh v0.1.1, [065daa3d](https://github.com/mrjackwills/adsbdb/commit/065daa3d6a4efa28a75bb7fe97ed2c94c426966d),

### Docs
+ readme updated, [94e1ea83](https://github.com/mrjackwills/adsbdb/commit/94e1ea83d36802876f072695065aac5df02f2c38),
+ comment typos fixed, [9d799ca3](https://github.com/mrjackwills/adsbdb/commit/9d799ca37aa968a228efe77667c6e0084d1305f0),
+ comments updated, [b1ccd36e](https://github.com/mrjackwills/adsbdb/commit/b1ccd36e6615922a8f6bf543a882fbf21f510195),

### Features
+ NNumber, ModeS & Callsign new_types, [6a42752e](https://github.com/mrjackwills/adsbdb/commit/6a42752e3395a837fb1abc42e73768d5ec2b583c),
+ Exit with code 1 if no .env file found, [0939a2d3](https://github.com/mrjackwills/adsbdb/commit/0939a2d38ffd633a029eee6e95c21062249e3e45),
+ UnknownAC (Aircraft/Callsign) enum, [596cfa07](https://github.com/mrjackwills/adsbdb/commit/596cfa07ac0704aaa3f8efd7d07d029e2a732c0c),

### Fixes
+ ttl as isize instead of usize, [84dbbf02](https://github.com/mrjackwills/adsbdb/commit/84dbbf02d66bfbf6b529f82a694ea4bb3946d419),
+ Cargo.lock tracked, [366a90ee](https://github.com/mrjackwills/adsbdb/commit/366a90eeb52122ec46b18395d2aac83363178be7),
+ cache aircraft/flightroute with Cache enum, [5118d3b4](https://github.com/mrjackwills/adsbdb/commit/5118d3b42a043e72a02a9f31daaf7ca7608f4b5c),
+ SQL query uppercase SQL reserved words, [e918e88c](https://github.com/mrjackwills/adsbdb/commit/e918e88c022d3d8b903156ccc82a03387edc07d5),
+ website added Aircraft Value table, [5ef5e1c7](https://github.com/mrjackwills/adsbdb/commit/5ef5e1c7063eba42a3728ef2fcf94de42cd93258),
+ try/catch on website script, [94be3918](https://github.com/mrjackwills/adsbdb/commit/94be3918d43719431960c2479fa0df57adec2743),
+ print version number when starting, [19de8a9d](https://github.com/mrjackwills/adsbdb/commit/19de8a9d2c8a4c3ae2dd0b8cb2e01722130e5f00),

### Refactors
+ get_addr() for creating axum usable address from &env fix: get_api_version use spit instead of chars, [e6657a0a](https://github.com/mrjackwills/adsbdb/commit/e6657a0a2225c0a1eb4ce4bacaa65b6e7d96eac0),
+ photo_scraper return Option<T> instead of Result<Option<T>, ApiError>, [842adfc9](https://github.com/mrjackwills/adsbdb/commit/842adfc90212431a0aedf7368520909264d21a65),
+ dead code removed, [97e57f11](https://github.com/mrjackwills/adsbdb/commit/97e57f116349beef4cd62a5daf67f6bcb6cd4753),, [321db5d9](https://github.com/mrjackwills/adsbdb/commit/321db5d9ac5cc2b4ffde04a69bd9d5ea3ce3cbc2),
+ sql query syntax tweaked, [40e5b5d0](https://github.com/mrjackwills/adsbdb/commit/40e5b5d0fd403a4d60edaff4ef1648cb4878ad10),
+ AppError into own module, [fbc6be14](https://github.com/mrjackwills/adsbdb/commit/fbc6be1428544c4b7e0425273a35640c205ab32d),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.15'>v0.0.15</a>
### 2022-09-07

### Chores
+ Dependencies - tokio updated, anyhow removed, [83c361d0](https://github.com/mrjackwills/adsbdb/commit/83c361d0e86a94108480b7b22b940d9f631d69f8),
+ dev container updated, from buster to bullseye, [8ec1b8e9](https://github.com/mrjackwills/adsbdb/commit/8ec1b8e9d47de8a501905a17717d97ffef26859a),

### Features
+ store cache values in using Redis Hashes, [42871bec](https://github.com/mrjackwills/adsbdb/commit/42871bec7941178467cedc44923dc79ba783a391),
+ website response explanation added Midpoint, [7639eec2](https://github.com/mrjackwills/adsbdb/commit/7639eec2dabde108160b19649f4f3ae040171c25),

### Fixes
+ postgres queries use uppercase text for SQL lang, [8ad0d341](https://github.com/mrjackwills/adsbdb/commit/8ad0d341e7e26d7b0e6ad0ad9205146ba9fc7c1e),
+ N_Number functions replace unwrwaps() with map_or_else, [aabcdda0](https://github.com/mrjackwills/adsbdb/commit/aabcdda0f5eeac2478c0b2bc372d8bd8e5143860),

### Refactors
+ ModelAircraft use &self, instead of &Self, as param, [4c391778](https://github.com/mrjackwills/adsbdb/commit/4c39177852ca9d82e492cbd26bf7c6ce4a4c1669),
+ Redis, key.to_string() once, and optional_null turbofish matching [85bbb6bf](https://github.com/mrjackwills/adsbdb/commit/85bbb6bfa423bde8ec865d8c745e1a1a014f4b1d),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.14'>v0.0.14</a>
### 2022-08-12

### Chores
+ aggressive linting, [0fa03c92](https://github.com/mrjackwills/adsbdb/commit/0fa03c922b0dedeb1c2a35ea8d49f7e456d06dc7),
+ dev docker container updated, [95faeef0](https://github.com/mrjackwills/adsbdb/commit/95faeef0ab6888b423cb2fba33126f4367149f9b), [ae77cb62](https://github.com/mrjackwills/adsbdb/commit/ae77cb62039cdbd1321604df5b60530c7378f7fa),
+ dependencies updated, [7b82d9d7](https://github.com/mrjackwills/adsbdb/commit/7b82d9d7a609e00674d59f158da497fdd74b3422),

### Docs
+ readme updated, [24037f9d](https://github.com/mrjackwills/adsbdb/commit/24037f9d36be22d3907361f62a5c5c61461af537),

### Features
+ api.Dockerfile switch from Alpine to Debian Bullseye, [d8fa2c07](https://github.com/mrjackwills/adsbdb/commit/d8fa2c0747dee8e741137a7c711cf3b2a073890f), [e5b062d8](https://github.com/mrjackwills/adsbdb/commit/e5b062d837f56db5f01b8a60e5dea04849e89b1a),
+ log to file as json, [47b769e1](https://github.com/mrjackwills/adsbdb/commit/47b769e1959b973957dea89cda2eed5b97487de4), [669d6dc4](https://github.com/mrjackwills/adsbdb/commit/669d6dc4d4251086397f3c2cdc1dced0fd95749c),

### Fixes
+ impl From\<ModelAircraft> for ResponseAircraft, [6079d32d](https://github.com/mrjackwills/adsbdb/commit/6079d32de505b63b04fa0d9bf0adb1c2ab702dfc),
+ untrack Cargo.lock, [9bf63802](https://github.com/mrjackwills/adsbdb/commit/9bf63802cefcb9c903e836fd279a0e8c81fe9d62),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.13'>v0.0.13</a>
### 2022-08-04

### Chores
+ aggressive linting: nursery, pedantic, and unused_unwraps, [b6716880](https://github.com/mrjackwills/adsbdb/commit/b6716880fc7e5c5b168d9aeafc9288ef9dc542c8), [7a87c386](https://github.com/mrjackwills/adsbdb/commit/7a87c3864702ae7a2cbb2e7b5fc7602cd11df6fd), [13e30b0a](https://github.com/mrjackwills/adsbdb/commit/13e30b0a0179c47f14474f824fcdb78612495479),
+ dependencies updated, [ce1ef872](https://github.com/mrjackwills/adsbdb/commit/ce1ef872fe81501dc473b71def7710bd2141fdbd),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.12'>v0.0.12</a>
### 2022-07-21

### Chores
+ dependencies updated, [81334ac9](https://github.com/mrjackwills/adsbdb/commit/81334ac97569d011613e81a366aa42eb28efc0fc),

### Features
+ parse server bind_address from env.host_name & env.port, [1f66fb84](https://github.com/mrjackwills/adsbdb/commit/1f66fb84a4825d2ba9e17a9e16fdded0f33ebdc0),
+ parse env from file, closes [#4](https://github.com/mrjackwills/adsbdb/issues/4), [e3d0429f](https://github.com/mrjackwills/adsbdb/commit/e3d0429fe359cfbf5050c090835b97e5cb0ce588),
+ log to file and stdout, [c709446d](https://github.com/mrjackwills/adsbdb/commit/c709446db67d31ce4235cb226ff920a532caa329),
+ api.dev/Dockerfile added, [97f3fe03](https://github.com/mrjackwills/adsbdb/commit/97f3fe03db9f1c5c0b579cc68b1b63035f987e64),
+ redis conf create using .env, [a4c30f3b](https://github.com/mrjackwills/adsbdb/commit/a4c30f3ba96cb3d5efcdc57abf7af743b723f743),

### Fixes
+ Rate limit only set ttl if limit has been hit, or no key exists, [acb51fee](https://github.com/mrjackwills/adsbdb/commit/acb51fee4de826f11cfa59d37f385a426c4b5ccd),
+ change docker mount locations of databases & logs, [710066a2](https://github.com/mrjackwills/adsbdb/commit/710066a250dd364c8418395b121fa5d7767ce0b8),

### Refactors
+ run.sh & create_release.sh updated, [8855e03e](https://github.com/mrjackwills/adsbdb/commit/8855e03e384882606c00a2e4b3f028e13f1d2f83),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.11'>v0.0.11</a>
### 2022-06-17

### Chores
+ Update sqlx to v0.6.0, [ddf6932b](https://github.com/mrjackwills/adsbdb/commit/ddf6932b67c482c13ce441e5cf47576dafb7fb4c),

### Features
+ Use tower_http for body_limit checks, deals with edge cases better than axum extractor, [fe30bcd0](https://github.com/mrjackwills/adsbdb/commit/fe30bcd0443856d43a12c7bd396cccd91611eac9),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.10'>v0.0.10</a>
### 2022-06-16

### Docs
+ Add twitter links to Readme.md & site, [904259a2](https://github.com/mrjackwills/adsbdb/commit/904259a21018e34e5b73696758af574a2e17f768),

### Features
+ Return Result<(), AppError> in main(), [8ca3ad3e](https://github.com/mrjackwills/adsbdb/commit/8ca3ad3e3ffb0dc8dd4962042c3989902b7dbb68),
+ Use match in ratelimit middleware, to remove unwrap(), [2ea55d12](https://github.com/mrjackwills/adsbdb/commit/2ea55d12d733be51d210cdceb2a8ef82d1a7bea6),
+ Add connection timeouts to postgres & redis, [5e242efa](https://github.com/mrjackwills/adsbdb/commit/5e242efa7883329efe95b7659a4cf81a63e3a8d3),
+ create_release.sh update api.Dockerfile to download latest build from github, [9f29591d](https://github.com/mrjackwills/adsbdb/commit/9f29591d0018a499a982e380738bdff676dff456),

### Fixes
+ Remove ModelAircraft get unwrap, [2a28831c](https://github.com/mrjackwills/adsbdb/commit/2a28831c58bf1b02915e9b6b49ff330864778a67),

### Refactors
+ Route handlers renamed from method_routename to routename_method, [aaba380c](https://github.com/mrjackwills/adsbdb/commit/aaba380cb217ba5ee3ca0142f1c4131eeb0a2692),
+ unused code removed, [879afd0c](https://github.com/mrjackwills/adsbdb/commit/879afd0c2ff6ce4bf4b42c2b0c2a793221ddfd02),

### Tests
+ Use a TestSetup struct to contain test data, impl finish() to close db connection at end of test, [693bb60c](https://github.com/mrjackwills/adsbdb/commit/693bb60c66fdf7d53e839d4f875d552d44b6ff76),


# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.9'>v0.0.9</a>
### 2022-06-13

### Chores
+ Cargo.lock dependencies updated, [630d810c](https://github.com/mrjackwills/adsbdb/commit/630d810c8f6678fd31dab2f0a5f76647b4e84e8a),

### Fixes
+ create_release.sh sed fix, removed hard-coded value, [d3dac1b9](https://github.com/mrjackwills/adsbdb/commit/d3dac1b94a576d8aa5d4ab704f04fb4f9e2a1f53),

### Refactors
+ Change to flightroute response, use origin, destination, and occasionally midpoint, keys, all which contain an Airport Value, [2f52c9fc](https://github.com/mrjackwills/adsbdb/commit/2f52c9fcd010c51ae66521ec354ee333563a7f61),
+ Api Dockerfile download binary from github instead of building, [d69ad32a](https://github.com/mrjackwills/adsbdb/commit/d69ad32a585be102959a38e5b3196817e0123a3b),
+ github workflow renamed, [5e7ee6fe](https://github.com/mrjackwills/adsbdb/commit/5e7ee6fe923aa886f894e4a765391709cc8e34d5),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.8'>v0.0.8</a>
### 2022-06-12

### Chores
+ Cargo.toml update dependencies, [23e6e0c8](https://github.com/mrjackwills/adsbdb/commit/23e6e0c8abcca091e6a62d1795e4a645faeec96f),

### Docs
+ readme updated, [126e544e](https://github.com/mrjackwills/adsbdb/commit/126e544e24f151bbd07824a65100a24454f60198), [48d4c2d4](https://github.com/mrjackwills/adsbdb/commit/48d4c2d42f80c798b89ec889c8a8ed7fbed150e4),

### Features
+ N-Number to Mode-S conversion, also include n_number in aircraft response, closes [#1](https://github.com/mrjackwills/adsbdb/issues/1), [2f0b9052](https://github.com/mrjackwills/adsbdb/commit/2f0b9052e1121022183da34bdd05e7d76e402a83),
+ Use ResponseAircraft/ResponseFlightRoute to return data to user, [ca1cd114](https://github.com/mrjackwills/adsbdb/commit/ca1cd114bbcbdeaf9623f43b9c2d6a8a2eca68c3),

### Fixes
+ use sqlx fetch_optional, [41122b83](https://github.com/mrjackwills/adsbdb/commit/41122b83a366f596b31df062776482fb31fc5f25),
+ init.db, elevation as INT, [efbdb34f](https://github.com/mrjackwills/adsbdb/commit/efbdb34f89561f6f6fed29a27a8b9c3bc9babae2),

### Refactors
+ Dead code removed, [3816f3b9](https://github.com/mrjackwills/adsbdb/commit/3816f3b9edbedf8f863cd8911eb894760eacff62),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.7'>v0.0.7</a>
### 2022-05-31

### Chores
+ docker containers bump alpine to 3.16, [d6d65f62](https://github.com/mrjackwills/adsbdb/commit/d6d65f6274a242fd5498a278673423e7745e8e61),

### Docs
+ Readme improved, [21b4c6e9](https://github.com/mrjackwills/adsbdb/commit/21b4c6e915cc8ceb6ec6b63232eff27b1e006013),

### Features
+ .github workflow build for x86_64 musl, [ed468442](https://github.com/mrjackwills/adsbdb/commit/ed468442b510656c64e1ce2c20c0b5a0c0dfb940),

### Fixes
+ website example responses fixed typo, [a4038a2b](https://github.com/mrjackwills/adsbdb/commit/a4038a2b2f3169f61aae288d83401b3c365c5369),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.6'>v0.0.6</a>
### 2022-05-10

### Chores
+ update dependacies, [af54e606](https://github.com/mrjackwills/adsbdb/commit/af54e606a91e6a46a578971c988009453a60a3da), 

### Features
+ set content-body to max length of 1024, [269f5a7f](https://github.com/mrjackwills/adsbdb/commit/269f5a7f3a2db1d0ba6e82085045f73fd7984e93),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.5'>v0.0.5</a>
### 2022-05-10

### Features
+ Added a DATA github issue template, and link to it on the site, [c939b89b](https://github.com/mrjackwills/adsbdb/commit/c939b89b2df2db4413bf474ee52a3dd8e9b1de3b),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.4'>v0.0.4</a>
### 2022-05-09

### Features
+ Basic website added, [ef0ddadf](https://github.com/mrjackwills/adsbdb/commit/ef0ddadf1d1610a2ae7ba481a28fbcb497faba44),
+ Update website version number on create release, [d91dc82c](https://github.com/mrjackwills/adsbdb/commit/d91dc82c2a78b23ba99199d0d20ff0110496efce),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.3'>v0.0.3</a>
### 2022-05-09

### Fixes
+ Docker init restore data from pg_dump fixed, api health_check fixed, [1927d0d9](https://github.com/mrjackwills/adsbdb/commit/1927d0d9324577304e400d1c6c6ff1eeb3ba8467),

# <a href='https://github.com/mrjackwills/adsbdb/releases/tag/v0.0.2'>v0.0.2</a>
### 2022-05-09

### Features
+ Init commit
