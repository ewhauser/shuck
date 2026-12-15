# Changelog

## [0.3.0](https://github.com/ewhauser/shuck/compare/v0.2.13...v0.3.0) (2026-12-15)


### ⚠ BREAKING CHANGES

* **api:** harden public analysis APIs ([#1268](https://github.com/ewhauser/shuck/issues/1268))
* **ast:** store source positions as u32 ([#1230](https://github.com/ewhauser/shuck/issues/1230))

### Features

* add PyPI-backed pre-commit support ([#949](https://github.com/ewhauser/shuck/issues/949)) ([f1b277b](https://github.com/ewhauser/shuck/commit/f1b277b23c5855b92345347cb28c79d2343bba57))
* **api:** harden public analysis APIs ([#1268](https://github.com/ewhauser/shuck/issues/1268)) ([e5f8733](https://github.com/ewhauser/shuck/commit/e5f87335f1c0058c89e4d6aa40658be6dfc4b879))
* **cli:** add google named rule selector ([#785](https://github.com/ewhauser/shuck/issues/785)) ([d6cb49f](https://github.com/ewhauser/shuck/commit/d6cb49f67cc0b6d28c1389f4d86fe32c0101811f))
* **cli:** list clean files as passing tests in JUnit output ([#1398](https://github.com/ewhauser/shuck/issues/1398)) ([9b51f85](https://github.com/ewhauser/shuck/commit/9b51f859e7ee71000183757436b413ee4ecf2ec2)), closes [#1298](https://github.com/ewhauser/shuck/issues/1298)
* **cli:** support stdin in native check ([#1160](https://github.com/ewhauser/shuck/issues/1160)) ([d9c4a06](https://github.com/ewhauser/shuck/commit/d9c4a06a8434c555d20ccbcb4d1eed76c818eb73))
* **config:** fall back to global ~/.config/shuck config ([#1143](https://github.com/ewhauser/shuck/issues/1143)) ([a7d659d](https://github.com/ewhauser/shuck/commit/a7d659d5e7e988f0e85f0317bfe9a31fff73aa1c))
* **discover:** detect zsh #compdef/#autoload files ([#1148](https://github.com/ewhauser/shuck/issues/1148)) ([49e4e71](https://github.com/ewhauser/shuck/commit/49e4e71b6986db74b4c6edba94ccd398fbed9886))
* **docs:** add website contracts guide ([#965](https://github.com/ewhauser/shuck/issues/965)) ([f033b1f](https://github.com/ewhauser/shuck/commit/f033b1fd16cc0e7dd48585fa7681c09087a2cce8))
* **formatter:** add range formatting support ([#1314](https://github.com/ewhauser/shuck/issues/1314)) ([e0ee308](https://github.com/ewhauser/shuck/commit/e0ee3085df0f89502c17c77ae8f0232b80b43242))
* **formatter:** expose format command by default ([#1059](https://github.com/ewhauser/shuck/issues/1059)) ([33283da](https://github.com/ewhauser/shuck/commit/33283daf3ea27bb429e182964333a342a4103af6))
* **formatter:** restore shell formatter ([#1053](https://github.com/ewhauser/shuck/issues/1053)) ([e62dd71](https://github.com/ewhauser/shuck/commit/e62dd71424b9cd563fb2b91532e7e9642e76a12e))
* **formatter:** support config-based file exclusions ([#1196](https://github.com/ewhauser/shuck/issues/1196)) ([4d4307c](https://github.com/ewhauser/shuck/commit/4d4307cb908d4387dd98bcaf4b5857d60bb477bc))
* **formatter:** support per-file shell configuration ([#1258](https://github.com/ewhauser/shuck/issues/1258)) ([e89c7b8](https://github.com/ewhauser/shuck/commit/e89c7b82037e9a71eb71fdde0bca0d1dfdbe9275))
* **linter:** add C016 stray control keyword rule ([#1042](https://github.com/ewhauser/shuck/issues/1042)) ([3a7949c](https://github.com/ewhauser/shuck/commit/3a7949cf83450fb932fc22270a1fc481d55d1640))
* **linter:** add C162 extra masked returns ([f66409a](https://github.com/ewhauser/shuck/commit/f66409afd98fe11e3f41a9c9873c17f348760abf))
* **linter:** add declarative built-in contracts ([#968](https://github.com/ewhauser/shuck/issues/968)) ([ad464f2](https://github.com/ewhauser/shuck/commit/ad464f23c4dd3362c92c74e13375be63c161161a))
* **linter:** add K006 rm rootish target rule ([e6a8b37](https://github.com/ewhauser/shuck/commit/e6a8b377f72eb115239c925baa353e79d2412426))
* **linter:** add K007 chmod sensitive path rule ([aa16519](https://github.com/ewhauser/shuck/commit/aa165195734cc29f7a2dedb23b6845adf672bb89))
* **linter:** add K008 fork bomb pattern rule ([c30c38f](https://github.com/ewhauser/shuck/commit/c30c38f78fd957cfeee225712edfa257482dd51b))
* **linter:** add S078 shebang shell policy rule ([0a89e43](https://github.com/ewhauser/shuck/commit/0a89e43106b4c507b19bd76593e4a3d421cc042a))
* **linter:** add S079 shebang form policy rule ([e648253](https://github.com/ewhauser/shuck/commit/e648253b97138451e16c0b3f8dbc6def89ef0efa))
* **linter:** add S080 script size threshold rule ([3f5e6d9](https://github.com/ewhauser/shuck/commit/3f5e6d9f7e5ade329dbe020fd4bb3ce9032aefcf))
* **linter:** add S081 file description rule ([f21518e](https://github.com/ewhauser/shuck/commit/f21518ec6c8364a56475b0f0c7b5ba1a448264ff))
* **linter:** add S082 todo format rule ([174fbd8](https://github.com/ewhauser/shuck/commit/174fbd8fb5df444561da25125b9d62f21709c65e))
* **linter:** add S083 missing function doc rule ([e72640d](https://github.com/ewhauser/shuck/commit/e72640d20b7f5a5eedba24f4a331206020c0f38f))
* **linter:** add S084 function doc content rule ([#1040](https://github.com/ewhauser/shuck/issues/1040)) ([68bec68](https://github.com/ewhauser/shuck/commit/68bec68e1848b606bff511f536d4359cec657190))
* **linter:** add S085 main entrypoint rule ([#1041](https://github.com/ewhauser/shuck/issues/1041)) ([a39cbb4](https://github.com/ewhauser/shuck/commit/a39cbb4548737ac42d5ec96fea3fe0f1bce22d1b))
* **linter:** fix c-style arithmetic diagnostics ([#1002](https://github.com/ewhauser/shuck/issues/1002)) ([d0d8f9f](https://github.com/ewhauser/shuck/commit/d0d8f9ffba2786b2e12ed16cda8d3845620c072f))
* **linter:** fix ssh local expansion diagnostics ([#1001](https://github.com/ewhauser/shuck/issues/1001)) ([8991782](https://github.com/ewhauser/shuck/commit/89917827c567299fc33b2fb655cef5eb26d8b7fc))
* **linter:** fix suspect closing quote diagnostics ([#1007](https://github.com/ewhauser/shuck/issues/1007)) ([eefbe2d](https://github.com/ewhauser/shuck/commit/eefbe2da7011e2e7e3140753604bea9847034f3c))
* **linter:** implement ambient contracts ([#964](https://github.com/ewhauser/shuck/issues/964)) ([4e16576](https://github.com/ewhauser/shuck/commit/4e16576a6e79d189a138373f887f9dc7c42af01e))
* **linter:** implement C016 stray closing keyword ([#1009](https://github.com/ewhauser/shuck/issues/1009)) ([e6dfe43](https://github.com/ewhauser/shuck/commit/e6dfe438ada3a1ce0deb3e766bd66aefb4bb72e9))
* **linter:** implement C023 leading zero arithmetic ([#1010](https://github.com/ewhauser/shuck/issues/1010)) ([75a44af](https://github.com/ewhauser/shuck/commit/75a44af96dcd44c32d8a9a0d12f3a75e0fcaa1d8))
* **linter:** implement C024 assignment spacing ([#1011](https://github.com/ewhauser/shuck/issues/1011)) ([0ca833d](https://github.com/ewhauser/shuck/commit/0ca833d7aa062818220b2c525b6d936c1f0289ac))
* **linter:** implement C027 bare done word ([#1012](https://github.com/ewhauser/shuck/issues/1012)) ([a394aa1](https://github.com/ewhauser/shuck/commit/a394aa19ce17973a9907bff7ebed27f73bfdef7d))
* **linter:** implement C031 bracket close spacing ([#1013](https://github.com/ewhauser/shuck/issues/1013)) ([9acbae6](https://github.com/ewhauser/shuck/commit/9acbae679bfe7abf018dcd90bfc81300c791f29b))
* **linter:** implement C032 jammed test bracket ([#1014](https://github.com/ewhauser/shuck/issues/1014)) ([dab0380](https://github.com/ewhauser/shuck/commit/dab0380d54d77217ac8b3942be7b7e2e5176304c))
* **linter:** implement C033 indented heredoc close ([98b68aa](https://github.com/ewhauser/shuck/commit/98b68aa1f5f9033710d42005f1f070f8ef176b52))
* **linter:** implement C034 unterminated if ([62f6c89](https://github.com/ewhauser/shuck/commit/62f6c89be566dde23c55bd753fdf35ff5c0a7e9f))
* **linter:** implement C044 bare glob command path ([8f2a5bb](https://github.com/ewhauser/shuck/commit/8f2a5bb4d08688d3982cec96f7d3ba801a03c921))
* **linter:** implement C045 diff marker line ([5c80793](https://github.com/ewhauser/shuck/commit/5c80793fa43a050b83ed1232a494ed1738f327c7))
* **linter:** implement C049 tautology chain ([#1019](https://github.com/ewhauser/shuck/issues/1019)) ([6b4e94f](https://github.com/ewhauser/shuck/commit/6b4e94fa50f5b186aac989132c9938de00cb6d35))
* **linter:** implement C051 duplicate redirect ([29883ee](https://github.com/ewhauser/shuck/commit/29883ee06af2e99fe62dfa1b281199a70281742d))
* **linter:** implement C052 assign special zero ([763e6a8](https://github.com/ewhauser/shuck/commit/763e6a802a9667f627edbc329c4d409dd612e4e0))
* **linter:** implement C053 spacey assign ([04e0f9e](https://github.com/ewhauser/shuck/commit/04e0f9ea289f745beeb7f07468ea4b1db5f1ccf7))
* **linter:** implement C158 implicit globals ([8a6ba6e](https://github.com/ewhauser/shuck/commit/8a6ba6eeced80b3c3f7d9efb80493799c0ef1214))
* **linter:** implement C159 mutable globals ([b0da635](https://github.com/ewhauser/shuck/commit/b0da63594dcb4e87f21781c8d56c68f422493e2a))
* **linter:** implement C160 unanchored source paths ([31d3df2](https://github.com/ewhauser/shuck/commit/31d3df26c81167c39cee8d4bfccc9f3f074b4f4b))
* **linter:** implement C161 function call ordering ([a46ae1f](https://github.com/ewhauser/shuck/commit/a46ae1fa730fb817a72c11fc3e30feb34e88a3b4))
* **linter:** implement remaining autofixes ([#1175](https://github.com/ewhauser/shuck/issues/1175)) ([7352f7d](https://github.com/ewhauser/shuck/commit/7352f7db61137df1e3af6e92dd04342886cf7622))
* **linter:** implement rule-local autofixes ([#1000](https://github.com/ewhauser/shuck/issues/1000)) ([f63f18b](https://github.com/ewhauser/shuck/commit/f63f18b8a49206659f1de2c3cb4e404810736fd4))
* **linter:** make ambient contracts declarative ([#969](https://github.com/ewhauser/shuck/issues/969)) ([3ddf40a](https://github.com/ewhauser/shuck/commit/3ddf40a1f45191afffe457d38ee6e7942d9564cd))
* **nix:** add flake package and installation docs ([#1389](https://github.com/ewhauser/shuck/issues/1389)) ([71e6e9f](https://github.com/ewhauser/shuck/commit/71e6e9fcefab16f39ba73327a6d405f95344abc0))
* **parser:** add GitHub Actions expression AST support ([#1270](https://github.com/ewhauser/shuck/issues/1270)) ([00fd650](https://github.com/ewhauser/shuck/commit/00fd650ab2a8e7a5f21cf06a99f42849b32b7ab7))
* **parser:** support zsh brace_ccl expansions ([#834](https://github.com/ewhauser/shuck/issues/834)) ([96aa400](https://github.com/ewhauser/shuck/commit/96aa40001e2dec2a3be8361cff55dbb104870885))
* **run:** add gbash and bashkit runtimes ([#791](https://github.com/ewhauser/shuck/issues/791)) ([c64e81d](https://github.com/ewhauser/shuck/commit/c64e81d0cd0549a6a00f2d255ba5aec58b36b58c))
* **run:** add managed shell runtime commands ([#787](https://github.com/ewhauser/shuck/issues/787)) ([8b2731e](https://github.com/ewhauser/shuck/commit/8b2731e7f3589310d2f50bd059c5e111bc41ee55))
* **run:** support BusyBox on Linux ([#792](https://github.com/ewhauser/shuck/issues/792)) ([01beeae](https://github.com/ewhauser/shuck/commit/01beeae4c8060968edb8d6ef0a8d4c9e2ea20bfa))
* **semantic,cli:** add # shuck: source= directive with opt-in target linting ([#1163](https://github.com/ewhauser/shuck/issues/1163)) ([776889f](https://github.com/ewhauser/shuck/commit/776889f5b1cfd341392c8788008385e2743311f6))
* **semantic:** add zsh plugin manager adapters ([#955](https://github.com/ewhauser/shuck/issues/955)) ([d72c322](https://github.com/ewhauser/shuck/commit/d72c322d5c28b01509e86818833cdac33c5cd1fd))
* **semantic:** resolve zsh plugin dependencies ([#959](https://github.com/ewhauser/shuck/issues/959)) ([5f92ac1](https://github.com/ewhauser/shuck/commit/5f92ac1f75b59eeaf18421a14a8d9e336eb0fd32))
* **semantic:** support ShellCheck source-path comments ([#1294](https://github.com/ewhauser/shuck/issues/1294)) ([5ae970a](https://github.com/ewhauser/shuck/commit/5ae970a55cf365eae32aed98c021a96cc70415f6))
* **server:** add document symbols ([#1045](https://github.com/ewhauser/shuck/issues/1045)) ([e05f65e](https://github.com/ewhauser/shuck/commit/e05f65ec6046c6c1d59a355cd926e8018b7d0980))
* **server:** add LSP call hierarchy for functions ([#1162](https://github.com/ewhauser/shuck/issues/1162)) ([921359b](https://github.com/ewhauser/shuck/commit/921359b37a181c14b2a4e2a882c726234d5c3dc7))
* **server:** add LSP editor features ([#1052](https://github.com/ewhauser/shuck/issues/1052)) ([923f249](https://github.com/ewhauser/shuck/commit/923f2493f05a73baab26cfd6429f161e791d6257))
* **server:** add semantic symbol hover ([#1050](https://github.com/ewhauser/shuck/issues/1050)) ([29be31f](https://github.com/ewhauser/shuck/commit/29be31f1c52337ca11796939847ae897b94371a3))
* **server:** add workspace symbols ([#1046](https://github.com/ewhauser/shuck/issues/1046)) ([bc82227](https://github.com/ewhauser/shuck/commit/bc822279e769059efe45719cb845367ce82fcb09))
* **server:** bootstrap LSP scaffold ([#813](https://github.com/ewhauser/shuck/issues/813)) ([8a8dcac](https://github.com/ewhauser/shuck/commit/8a8dcac29d901fafa55cf9e81f843e8bd681db9b))
* **server:** cache document analysis for LSP requests ([#1051](https://github.com/ewhauser/shuck/issues/1051)) ([ec1e1e7](https://github.com/ewhauser/shuck/commit/ec1e1e73d81d75ac6aaf3b380452db4e1a9245df))
* **server:** complete sourced functions ([#1232](https://github.com/ewhauser/shuck/issues/1232)) ([3a15223](https://github.com/ewhauser/shuck/commit/3a15223573d70f7f1cb7a0f195b20610012610e9))
* **server:** cross-file call hierarchy over a workspace call-graph index ([#1147](https://github.com/ewhauser/shuck/issues/1147)) ([6c3cd84](https://github.com/ewhauser/shuck/commit/6c3cd8429920f438277a941fff6748c791c8da08))
* **server:** enable cross-file rename by default ([#1243](https://github.com/ewhauser/shuck/issues/1243)) ([1d5cdc4](https://github.com/ewhauser/shuck/commit/1d5cdc4b2e263d36e1f46230e82fb769181bd2f8))
* **server:** enable workspace diagnostics by default ([#1242](https://github.com/ewhauser/shuck/issues/1242)) ([8814c4a](https://github.com/ewhauser/shuck/commit/8814c4a98f6e5a5819a55f142117e1cb190a373d))
* **server:** find sourced function references ([#1234](https://github.com/ewhauser/shuck/issues/1234)) ([ad703a0](https://github.com/ewhauser/shuck/commit/ad703a07e87cefbc940e868469fb8a787a2a291d))
* **server:** finish the remaining LSP behavior ([#821](https://github.com/ewhauser/shuck/issues/821)) ([a875ff9](https://github.com/ewhauser/shuck/commit/a875ff992db641f754eb4c7955665899ed1ba41c))
* **server:** hover sourced functions ([#1233](https://github.com/ewhauser/shuck/issues/1233)) ([bd477f7](https://github.com/ewhauser/shuck/commit/bd477f752b7248dcb2c93893a7d21f2186063f86))
* **server:** implement LSP diagnostics pipeline ([#815](https://github.com/ewhauser/shuck/issues/815)) ([5fa78b0](https://github.com/ewhauser/shuck/commit/5fa78b05e13aa92944d32785d48287ca47859be5))
* **server:** link resolvable source targets ([#1235](https://github.com/ewhauser/shuck/issues/1235)) ([c04d166](https://github.com/ewhauser/shuck/commit/c04d1662e5ed1a0e89343a4bfb90be872ffb299c))
* **server:** provide AST-based selection ranges ([#1240](https://github.com/ewhauser/shuck/issues/1240)) ([04a37e1](https://github.com/ewhauser/shuck/commit/04a37e156181c65aef6e9bd194148dc6209716b2))
* **server:** provide shell folding ranges ([#1239](https://github.com/ewhauser/shuck/issues/1239)) ([c017109](https://github.com/ewhauser/shuck/commit/c0171091d98550f0dfa8421bd39c73ae5fa18625))
* **server:** resolve sourced function definitions ([#1231](https://github.com/ewhauser/shuck/issues/1231)) ([22a547b](https://github.com/ewhauser/shuck/commit/22a547b63ae1a3a76a54aa9e545ed9775c7b25c4))
* **server:** support bounded workspace diagnostics ([#1241](https://github.com/ewhauser/shuck/issues/1241)) ([1a4571b](https://github.com/ewhauser/shuck/commit/1a4571b354fb567765ba801f62174e0496563c35))
* **server:** support cross-file variable navigation ([#1262](https://github.com/ewhauser/shuck/issues/1262)) ([722cfcd](https://github.com/ewhauser/shuck/commit/722cfcd7e09090de2e749abc512f47fa70a72b90))
* **wasm:** distribute Shuck through npm ([#1170](https://github.com/ewhauser/shuck/issues/1170)) ([748ce53](https://github.com/ewhauser/shuck/commit/748ce5326248e7e96d43b6e0af47e79304a8dfd4))
* **website:** add real-world repo benchmarks ([#800](https://github.com/ewhauser/shuck/issues/800)) ([c344ed3](https://github.com/ewhauser/shuck/commit/c344ed3e828768dd90a7ce5822e05a2940397b81))
* **zsh:** add plugin resolution support ([#944](https://github.com/ewhauser/shuck/issues/944)) ([e4c8560](https://github.com/ewhauser/shuck/commit/e4c85607ef35c01294cc33faa97a256533fddccf))


### Bug Fixes

* **api:** expose transitive rustdoc types ([#1269](https://github.com/ewhauser/shuck/issues/1269)) ([6cb2bad](https://github.com/ewhauser/shuck/commit/6cb2bad80ae2e5e0f14e52b6ea44f6777734d139))
* **ast:** stop backtick recovery scan at first close ([#1081](https://github.com/ewhauser/shuck/issues/1081)) ([7a82d8c](https://github.com/ewhauser/shuck/commit/7a82d8c9174b67118b03175f677c041fc5e7955c))
* **check:** resolve sourced files across input directories and ShellCheck directive roots ([#1420](https://github.com/ewhauser/shuck/issues/1420)) ([c401924](https://github.com/ewhauser/shuck/commit/c4019242d6e02451246f3fbd6c0c7b9650857e24)), closes [#1407](https://github.com/ewhauser/shuck/issues/1407)
* **ci:** make cargo audit installation reproducible ([#1166](https://github.com/ewhauser/shuck/issues/1166)) ([042fa10](https://github.com/ewhauser/shuck/commit/042fa104d50ee090f558ba781c83df58f12643d5))
* **cli:** add top-level version flag ([#940](https://github.com/ewhauser/shuck/issues/940)) ([4c757cf](https://github.com/ewhauser/shuck/commit/4c757cfd0a5ac6928fa240cec44532a7a0e03c46))
* **cli:** align full-output diagnostic highlights ([#782](https://github.com/ewhauser/shuck/issues/782)) ([3bbad9e](https://github.com/ewhauser/shuck/commit/3bbad9ef674a10bfb3843e565f654fc02f23e45c))
* **cli:** harden discovery, per-file I/O errors, write-back, and cache handling ([#1324](https://github.com/ewhauser/shuck/issues/1324)) ([8f0bb44](https://github.com/ewhauser/shuck/commit/8f0bb449bb84449bd0db6e2ad9f9176eb8b8d3c2))
* **cli:** retain unreported parse failures in ShellCheck compatibility mode ([#1388](https://github.com/ewhauser/shuck/issues/1388)) ([b726f32](https://github.com/ewhauser/shuck/commit/b726f322591dad011a57870d3f9e44303016d68e))
* **compat:** resolve source paths relative to the invocation directory ([#1421](https://github.com/ewhauser/shuck/issues/1421)) ([fb34261](https://github.com/ewhauser/shuck/commit/fb3426124f1bbfd73709238fd9eb135fda7906b1))
* **deps:** update dependency next to v16.2.11 [security] ([#1187](https://github.com/ewhauser/shuck/issues/1187)) ([c81e2a6](https://github.com/ewhauser/shuck/commit/c81e2a68c58fc8bdf20aebb9945737bafc3c5d69))
* **deps:** update dependency next to v16.2.6 [security] ([#996](https://github.com/ewhauser/shuck/issues/996)) ([9e15087](https://github.com/ewhauser/shuck/commit/9e150874a19658ea875fa0f20e64cd3aa1da6951))
* **deps:** update dependency next to v16.3.3 [security] ([#1284](https://github.com/ewhauser/shuck/issues/1284)) ([30814cd](https://github.com/ewhauser/shuck/commit/30814cdcb189e7d4b238f0c36701fbb31a78de38))
* **deps:** update dependency next to v16.3.6 [security] ([#1305](https://github.com/ewhauser/shuck/issues/1305)) ([904974e](https://github.com/ewhauser/shuck/commit/904974ecdfa1ca6655227fa240af8bf7a672fe7f))
* **deps:** update dependency next to v16.3.8 [security] ([#1311](https://github.com/ewhauser/shuck/issues/1311)) ([b2895e8](https://github.com/ewhauser/shuck/commit/b2895e8d8814ea77b409a5eca0686fe070e7b851))
* **deps:** update dependency next to v16.4.1 [security] ([#1349](https://github.com/ewhauser/shuck/issues/1349)) ([9e109b8](https://github.com/ewhauser/shuck/commit/9e109b87bd9f0c7b248d0f144e979e27f2732b24))
* **deps:** update dependency next to v16.4.5 [security] ([#1382](https://github.com/ewhauser/shuck/issues/1382)) ([14d216e](https://github.com/ewhauser/shuck/commit/14d216e39e5fe6d643ca364418fe4003aee54889))
* **discover:** analyze explicit shell inputs ([#1181](https://github.com/ewhauser/shuck/issues/1181)) ([09917ca](https://github.com/ewhauser/shuck/commit/09917ca93e4f56cfc2d3c6258685a815dbcebe1d))
* **discover:** skip explicit plain YAML files ([#1199](https://github.com/ewhauser/shuck/issues/1199)) ([b6d4c00](https://github.com/ewhauser/shuck/commit/b6d4c00d61c565fcf2cb71fc7efacbe738b54598))
* **discover:** walk in a stable order when limits apply ([#1355](https://github.com/ewhauser/shuck/issues/1355)) ([b34f8e2](https://github.com/ewhauser/shuck/commit/b34f8e2fb0a4b17ecb2e7c0bda50083a93b42c2c))
* **extract:** map block scalar runs with leading blank lines and folded lines ([#1322](https://github.com/ewhauser/shuck/issues/1322)) ([2420ddc](https://github.com/ewhauser/shuck/commit/2420ddcd29df5e385f6b5d37c5380b3185d20857))
* **formatter:** derive range formatting edits from whole-file formatting ([#1323](https://github.com/ewhauser/shuck/issues/1323)) ([54eda56](https://github.com/ewhauser/shuck/commit/54eda566358b7b0e0d044a7e85ebaf5fcf9994bf))
* **formatter:** honor command substitution continuation style ([#1179](https://github.com/ewhauser/shuck/issues/1179)) ([0a9db31](https://github.com/ewhauser/shuck/commit/0a9db31a893417ffc39661b467991487b9becfe2))
* **formatter:** improve shfmt corpus conformance ([#1063](https://github.com/ewhauser/shuck/issues/1063)) ([0198a48](https://github.com/ewhauser/shuck/commit/0198a481d8bb944b748af93c43cb470a4b8e41c7))
* **formatter:** keep one-line case branches with switch-case-indent ([#1393](https://github.com/ewhauser/shuck/issues/1393)) ([a976d37](https://github.com/ewhauser/shuck/commit/a976d37cc3da971b2df29fe3d248a32af803ee1e)), closes [#1360](https://github.com/ewhauser/shuck/issues/1360)
* **formatter:** preserve heredocs in array substitutions ([#1167](https://github.com/ewhauser/shuck/issues/1167)) ([c24f73b](https://github.com/ewhauser/shuck/commit/c24f73bb0eb70a8e2dff125fc141e87361b0143b))
* **formatter:** preserve multiline literal indentation ([#1260](https://github.com/ewhauser/shuck/issues/1260)) ([a06e9f7](https://github.com/ewhauser/shuck/commit/a06e9f7bce347cd66f432e4cae4cccc697b7894b))
* **formatter:** respect exclusions for stdin filenames ([#1256](https://github.com/ewhauser/shuck/issues/1256)) ([1783fb8](https://github.com/ewhauser/shuck/commit/1783fb86740ac9133bae42a18a74cad59758dad4))
* **formatter:** restore shfmt parity ([#1057](https://github.com/ewhauser/shuck/issues/1057)) ([f7ca339](https://github.com/ewhauser/shuck/commit/f7ca339ecd7c2a4da177d446577920065fc09294))
* **formatter:** restore the shfmt benchmark oracle and fix content-changing output ([#1332](https://github.com/ewhauser/shuck/issues/1332)) ([abc6693](https://github.com/ewhauser/shuck/commit/abc66939548f2b8f0abce4aae22b23be40bce082))
* **formatter:** stop changing script behavior, harden deep inputs ([#1330](https://github.com/ewhauser/shuck/issues/1330)) ([54cdc49](https://github.com/ewhauser/shuck/commit/54cdc49c25e13399eb62389818586125f4e9ec77))
* keep quoted text intact in process substitutions and replacement patterns ([#1416](https://github.com/ewhauser/shuck/issues/1416)) ([5fbae80](https://github.com/ewhauser/shuck/commit/5fbae805b47ac4189618c2fa27a65f5c5c78567f))
* **linter:** account for zsh array fanout in word facts ([#837](https://github.com/ewhauser/shuck/issues/837)) ([e14d30c](https://github.com/ewhauser/shuck/commit/e14d30c9308331705c343bb3d0a44a3adf541103))
* **linter:** account for zsh file expansion order ([#839](https://github.com/ewhauser/shuck/issues/839)) ([9361305](https://github.com/ewhauser/shuck/commit/936130556dbce3e1fca9066c46b1813d8e91ffca))
* **linter:** account for zsh glob_subst in loop facts ([#836](https://github.com/ewhauser/shuck/issues/836)) ([5689e88](https://github.com/ewhauser/shuck/commit/5689e889e8f5050c22ba17472ebf165a7498d79d))
* **linter:** add documented autofixes ([#999](https://github.com/ewhauser/shuck/issues/999)) ([209d590](https://github.com/ewhauser/shuck/commit/209d590ce255c90cff5e7c340af2705d95490064))
* **linter:** add S042 autofix ([#982](https://github.com/ewhauser/shuck/issues/982)) ([709b56d](https://github.com/ewhauser/shuck/commit/709b56d372024062a015bc9c2543e0740b5cdf64))
* **linter:** add zsh framework contracts ([#970](https://github.com/ewhauser/shuck/issues/970)) ([bd78a60](https://github.com/ewhauser/shuck/commit/bd78a607df0d5d96f0b36c4d7e9cad1830a64438))
* **linter:** add zsh framework contracts for C006 ([#973](https://github.com/ewhauser/shuck/issues/973)) ([6845632](https://github.com/ewhauser/shuck/commit/684563246e3f4583faea2b45b143c828f2a9b560))
* **linter:** allow zsh brace-expanded declaration assignments ([#861](https://github.com/ewhauser/shuck/issues/861)) ([dbd3770](https://github.com/ewhauser/shuck/commit/dbd377053c4f00472139e8aca8c2f51c0247b123))
* **linter:** allow zsh plain array scalar reads ([#809](https://github.com/ewhauser/shuck/issues/809)) ([9fb5557](https://github.com/ewhauser/shuck/commit/9fb5557f635bda2ce251e5ec90350e24295cd71e))
* **linter:** avoid recovered command lookup panics ([#941](https://github.com/ewhauser/shuck/issues/941)) ([d473093](https://github.com/ewhauser/shuck/commit/d4730931d05386193d23508243a0f58fd3ad4217))
* **linter:** centralize active glob behavior in facts ([#844](https://github.com/ewhauser/shuck/issues/844)) ([e971618](https://github.com/ewhauser/shuck/commit/e9716181e7475c175f48e6d9b2ae62c578973f4a))
* **linter:** classify jq named file arguments before filters ([#1350](https://github.com/ewhauser/shuck/issues/1350)) ([e223915](https://github.com/ewhauser/shuck/commit/e2239153eba41b5665d6086f3935f5d26ee0e7d3))
* **linter:** consume zsh WORDCHARS assignments ([#929](https://github.com/ewhauser/shuck/issues/929)) ([9ec3aa2](https://github.com/ewhauser/shuck/commit/9ec3aa2757102544813b9e8f8ff22031c13b9e13))
* **linter:** exempt every perl argument from C005 ([#1351](https://github.com/ewhauser/shuck/issues/1351)) ([01805cc](https://github.com/ewhauser/shuck/commit/01805cce104e76eb735be20aad217444737fb90c))
* **linter:** explain terminating function calls ([#1156](https://github.com/ewhauser/shuck/issues/1156)) ([ce0091f](https://github.com/ewhauser/shuck/commit/ce0091facc79966f40ea18037953d318de2aa274))
* **linter:** guard recovered quote span past EOF ([#1316](https://github.com/ewhauser/shuck/issues/1316)) ([3c25904](https://github.com/ewhauser/shuck/commit/3c259040310e0ffe7fcd2c27566f9bfaa2eefda1))
* **linter:** handle missing xargs option arguments ([#995](https://github.com/ewhauser/shuck/issues/995)) ([98c1359](https://github.com/ewhauser/shuck/commit/98c135983eab87d40567f22edeac948bec7588b0))
* **linter:** handle zsh brace_ccl in facts ([#842](https://github.com/ewhauser/shuck/issues/842)) ([f42db98](https://github.com/ewhauser/shuck/commit/f42db985c17225a1cd8e648c4b9bfc3a9b1bcceb))
* **linter:** handle zsh option-map commas ([#864](https://github.com/ewhauser/shuck/issues/864)) ([3334e31](https://github.com/ewhauser/shuck/commit/3334e31f210f682f63dec97429ca11b0df7511d0))
* **linter:** handle zsh positional parameter subscripts ([#958](https://github.com/ewhauser/shuck/issues/958)) ([07456ca](https://github.com/ewhauser/shuck/commit/07456cab418d7cde494b0a6904e299bf2db8bcef))
* **linter:** honor zsh split state in split facts ([#835](https://github.com/ewhauser/shuck/issues/835)) ([54580f5](https://github.com/ewhauser/shuck/commit/54580f5b6d0a8a0578e8eb9fdef9ac0c6f86663d))
* **linter:** isolate local array history by function ([#799](https://github.com/ewhauser/shuck/issues/799)) ([e4b8be1](https://github.com/ewhauser/shuck/commit/e4b8be184bb0ad4748aed37071b936f27ff7bb24))
* **linter:** keep autofixes from breaking scripts ([#1328](https://github.com/ewhauser/shuck/issues/1328)) ([688c439](https://github.com/ewhauser/shuck/commit/688c439184257e6573ff28a1495de8e66ab8c599))
* **linter:** keep unicode quote spans source-backed ([#998](https://github.com/ewhauser/shuck/issues/998)) ([e88f2f7](https://github.com/ewhauser/shuck/commit/e88f2f7130f964eb8a8be04e5525a1c5562a0ca4))
* **linter:** model powerlevel10k ambient contracts ([#967](https://github.com/ewhauser/shuck/issues/967)) ([e2cf65b](https://github.com/ewhauser/shuck/commit/e2cf65baaff6b6e45c1066a08f204618862ad4b6))
* **linter:** model zsh by-name builtin effects ([#866](https://github.com/ewhauser/shuck/issues/866)) ([8698cfc](https://github.com/ewhauser/shuck/commit/8698cfcef6a9bc5f5192cdcfe03ee3e3d2c2fe86))
* **linter:** model zsh function arity entrypoints ([#860](https://github.com/ewhauser/shuck/issues/860)) ([a998398](https://github.com/ewhauser/shuck/commit/a9983980d44dc348ae2ca4f66ecca7fb635c4d27))
* **linter:** model zsh octal arithmetic literals ([#845](https://github.com/ewhauser/shuck/issues/845)) ([60c0d84](https://github.com/ewhauser/shuck/commit/60c0d8453439b1acc25a2a8788b0c388c303ae88))
* **linter:** narrow C005 instructional output handling ([#972](https://github.com/ewhauser/shuck/issues/972)) ([916c04f](https://github.com/ewhauser/shuck/commit/916c04f47df502037f70f1a141c4eeee3ecc95cf))
* **linter:** partition indexed array facts by behavior ([#841](https://github.com/ewhauser/shuck/issues/841)) ([aa73d23](https://github.com/ewhauser/shuck/commit/aa73d23aad513e69fe440798d4bb30a811c98bcb))
* **linter:** preserve escaped backslashes in ANSI-C quotes ([#1380](https://github.com/ewhauser/shuck/issues/1380)) ([6c40a4d](https://github.com/ewhauser/shuck/commit/6c40a4d508465d1d22d948e9dbbfbdd7664681cf))
* **linter:** preserve single-argument zsh slices ([#1319](https://github.com/ewhauser/shuck/issues/1319)) ([f0c1141](https://github.com/ewhauser/shuck/commit/f0c11413ad4a773b443359d220055c46d1f0f549))
* **linter:** recognize zsh completion ambient variables ([#899](https://github.com/ewhauser/shuck/issues/899)) ([81534b2](https://github.com/ewhauser/shuck/commit/81534b28dda90e72b6f447e49c1ac8dec414ba57))
* **linter:** report S043/SC2148 whenever the target shell is unknown ([#1395](https://github.com/ewhauser/shuck/issues/1395)) ([8f7199b](https://github.com/ewhauser/shuck/commit/8f7199bd26464f9e25454fb2cabcaa2b7d7f6b3e))
* **linter:** respect zsh equals in assignment facts ([#838](https://github.com/ewhauser/shuck/issues/838)) ([fb1673e](https://github.com/ewhauser/shuck/commit/fb1673eb0cd9b868b8467084423c6238ee539dd4))
* **linter:** stop zsh scalar locals inheriting array refs ([#803](https://github.com/ewhauser/shuck/issues/803)) ([13548e5](https://github.com/ewhauser/shuck/commit/13548e563310cfcdd628b86979db44dfc8a8237d))
* **linter:** suppress zsh delayed expansion C005 ([#863](https://github.com/ewhauser/shuck/issues/863)) ([b75fd7b](https://github.com/ewhauser/shuck/commit/b75fd7bc80f53957631405feb13b124adfba65b7))
* **linter:** suppress zsh literal map key reads ([#916](https://github.com/ewhauser/shuck/issues/916)) ([2930bbb](https://github.com/ewhauser/shuck/commit/2930bbb3725baa534944483a613178fb11521422))
* **linter:** suppress zsh option-map arithmetic keys ([#810](https://github.com/ewhauser/shuck/issues/810)) ([c4e739e](https://github.com/ewhauser/shuck/commit/c4e739e483a4d4e20acb7a09215963221121756c))
* **linter:** tighten powerlevel10k runtime contracts ([#971](https://github.com/ewhauser/shuck/issues/971)) ([428cfeb](https://github.com/ewhauser/shuck/commit/428cfeb2fc5716a1dc2ded6877344254f9456f8c))
* **linter:** treat zsh config namespaces as consumed ([#862](https://github.com/ewhauser/shuck/issues/862)) ([f91429c](https://github.com/ewhauser/shuck/commit/f91429cd80ac0b1105f0c83f2a20632555adf816))
* **linter:** validate smart quote source spans on recovered parses ([#1310](https://github.com/ewhauser/shuck/issues/1310)) ([c3793ab](https://github.com/ewhauser/shuck/commit/c3793ab879469092b6d360c06076eaf0cf1d9ce8))
* narrow zsh array scalar diagnostics ([#889](https://github.com/ewhauser/shuck/issues/889)) ([4832ec4](https://github.com/ewhauser/shuck/commit/4832ec4cbbd54354fe606b2006e9acb4be7a3484))
* **parser:** accept zsh short-form if, while, and until commands ([#1397](https://github.com/ewhauser/shuck/issues/1397)) ([9cb0c08](https://github.com/ewhauser/shuck/commit/9cb0c081a7983ddf42bbca35f9c7acc9065f6a2f))
* **parser:** bound nesting, chain length, and reparse cost for adversarial input ([#1329](https://github.com/ewhauser/shuck/issues/1329)) ([24e84d9](https://github.com/ewhauser/shuck/commit/24e84d948a75aa131de39943d624ed7f3e7402e2))
* **parser:** bound simple command parsing with fuel ([#1159](https://github.com/ewhauser/shuck/issues/1159)) ([373977d](https://github.com/ewhauser/shuck/commit/373977d2949fc6270aa1b15f220193b77a22b1aa))
* **parser:** handle corpus shell edge cases ([#1062](https://github.com/ewhauser/shuck/issues/1062)) ([e0d948d](https://github.com/ewhauser/shuck/commit/e0d948d398ed20aff4168477d7a885750a424a18))
* **parser:** handle heredoc array parameter forms ([#912](https://github.com/ewhauser/shuck/issues/912)) ([258b043](https://github.com/ewhauser/shuck/commit/258b0432292a1a0d0e7703569bc9444b99851a69))
* **parser:** handle zsh length parameter operations ([#915](https://github.com/ewhauser/shuck/issues/915)) ([549b941](https://github.com/ewhauser/shuck/commit/549b94153bd884840f62a558421dd6a92a06ffbe))
* **parser:** handle zsh numeric assignments ([#851](https://github.com/ewhauser/shuck/issues/851)) ([7c23270](https://github.com/ewhauser/shuck/commit/7c23270c4ace68d7bf57068b8b9023fc8dc0fa9e))
* **parser:** isolate command substitution quotes in parameter operands ([#1361](https://github.com/ewhauser/shuck/issues/1361)) ([5312be6](https://github.com/ewhauser/shuck/commit/5312be6528432a3c395dae3c72ae2d71dd540e4b))
* **parser:** keep heredoc replay ordered when a body is read from replayed text ([#1354](https://github.com/ewhauser/shuck/issues/1354)) ([8510179](https://github.com/ewhauser/shuck/commit/8510179f188c82d339bf662e46a8284ee886d7b0)), closes [#1353](https://github.com/ewhauser/shuck/issues/1353)
* **parser:** keep N&gt;&WORD and N&lt;&WORD redirect targets intact as descriptor dups ([#1334](https://github.com/ewhauser/shuck/issues/1334)) ([be93088](https://github.com/ewhauser/shuck/commit/be9308893de342aae26da7f780a1245c4d11d29f))
* **parser:** parse `[` in regex bracket expressions and unmatched `{` words ([#1418](https://github.com/ewhauser/shuck/issues/1418)) ([84df98a](https://github.com/ewhauser/shuck/commit/84df98a975f49eee58d6c18400a385732d98f87b))
* **parser:** parse unbraced zsh subscripts ([#796](https://github.com/ewhauser/shuck/issues/796)) ([653d2fa](https://github.com/ewhauser/shuck/commit/653d2faebf7042be9f304923e4c2ce200367cad1))
* **parser:** parse zsh $+name subscripts ([#798](https://github.com/ewhauser/shuck/issues/798)) ([fb00399](https://github.com/ewhauser/shuck/commit/fb0039930dc815db467ad4c21cd8889e667b9c6c))
* **parser:** preserve case patterns in process substitutions ([#1381](https://github.com/ewhauser/shuck/issues/1381)) ([76aaf2e](https://github.com/ewhauser/shuck/commit/76aaf2e5dd7cc063f171bc739992d86756b37275))
* **parser:** preserve command substitution spans ([#1064](https://github.com/ewhauser/shuck/issues/1064)) ([60e715a](https://github.com/ewhauser/shuck/commit/60e715a4447904851edd6e71e7e4e7c1c4320f1b))
* **parser:** preserve unterminated quote locations ([#1180](https://github.com/ewhauser/shuck/issues/1180)) ([8b9d310](https://github.com/ewhauser/shuck/commit/8b9d3103023d62a2d91c75d9d28cbf411e3858bd))
* **parser:** recognize multi-digit file descriptor prefixes ([#1335](https://github.com/ewhauser/shuck/issues/1335)) ([bfadada](https://github.com/ewhauser/shuck/commit/bfadada0670d553c5669b481b8665aeb667e0bea))
* **parser:** respect quotes in substitution patterns ([#1412](https://github.com/ewhauser/shuck/issues/1412)) ([76611df](https://github.com/ewhauser/shuck/commit/76611dfe38f875a2d1393cd244a36df278c12776))
* **parser:** respect zsh glob option state ([#827](https://github.com/ewhauser/shuck/issues/827)) ([3c1973a](https://github.com/ewhauser/shuck/commit/3c1973a7fba5799b88b683983735d30eb0bf7af5))
* **parser:** support upstream zsh function and glob forms ([#831](https://github.com/ewhauser/shuck/issues/831)) ([0be09e7](https://github.com/ewhauser/shuck/commit/0be09e710dacd43afabe42bdc5f8073d47451864))
* **release:** use supported macOS runner for Apple Silicon ([#1376](https://github.com/ewhauser/shuck/issues/1376)) ([4eeda5f](https://github.com/ewhauser/shuck/commit/4eeda5fa0c687249a30b5cf41762b8901b758b90))
* **release:** verify dist installer with portable checksum commands ([#1379](https://github.com/ewhauser/shuck/issues/1379)) ([9af2bb6](https://github.com/ewhauser/shuck/commit/9af2bb6957c849362489d103a9d2c9ca2c7fdfe3))
* **run:** accept shell registry schema v3 ([#1157](https://github.com/ewhauser/shuck/issues/1157)) ([2a91b4a](https://github.com/ewhauser/shuck/commit/2a91b4ae0115e69bb8bc3654d36d8981599af6da))
* **run:** harden managed shell downloads and release workflows ([#1327](https://github.com/ewhauser/shuck/issues/1327)) ([157e4e0](https://github.com/ewhauser/shuck/commit/157e4e08414f1d77f7fcbe72835bdff275a3946f))
* **run:** retry ETXTBSY during system version probes ([#947](https://github.com/ewhauser/shuck/issues/947)) ([bec5041](https://github.com/ewhauser/shuck/commit/bec5041b2b0d3f98c93423bcf17caa178857b999))
* **run:** support shell registry manifests ([#789](https://github.com/ewhauser/shuck/issues/789)) ([4a09e4f](https://github.com/ewhauser/shuck/commit/4a09e4ff82ba19907ae431754e3e57e6226f1878))
* **semantic:** bound zsh runtime summary reuse ([#896](https://github.com/ewhauser/shuck/issues/896)) ([ba903c9](https://github.com/ewhauser/shuck/commit/ba903c9e931f06f05960a210acc034e40ba920f1))
* **semantic:** cache zsh function option summaries ([#840](https://github.com/ewhauser/shuck/issues/840)) ([cf6cb80](https://github.com/ewhauser/shuck/commit/cf6cb80653f8ae578a7dc79927e0708da5374792))
* **semantic:** handle zsh associative runtime keys ([#849](https://github.com/ewhauser/shuck/issues/849)) ([1394489](https://github.com/ewhauser/shuck/commit/13944898e0a96e71cbf4b140dcb33bc2d87167cc))
* **semantic:** handle zsh regex match state ([#853](https://github.com/ewhauser/shuck/issues/853)) ([cd484e4](https://github.com/ewhauser/shuck/commit/cd484e4196f563874efd1652dd2d82def8d71b09))
* **semantic:** ignore zsh existence probe reads ([#846](https://github.com/ewhauser/shuck/issues/846)) ([7ba3ce8](https://github.com/ewhauser/shuck/commit/7ba3ce87be53cc1fc2eb5f58a1b7db05870d9d63))
* **semantic:** ignore zsh subscript flags in fallback references ([#1309](https://github.com/ewhauser/shuck/issues/1309)) ([4586505](https://github.com/ewhauser/shuck/commit/4586505a6a04841dd70599710e720ca81135ac0c))
* **semantic:** model deferred zsh plugin reads ([#948](https://github.com/ewhauser/shuck/issues/948)) ([4ead005](https://github.com/ewhauser/shuck/commit/4ead005841bc59acb6952ca02ae21bbd6f5f09c4))
* **semantic:** model unresolved zsh reply helper outputs ([#960](https://github.com/ewhauser/shuck/issues/960)) ([3b34dd7](https://github.com/ewhauser/shuck/commit/3b34dd752c4ef522bb0a914671bd1d931b222707))
* **semantic:** model zparseopts targets ([#859](https://github.com/ewhauser/shuck/issues/859)) ([0be9c62](https://github.com/ewhauser/shuck/commit/0be9c622d49ca6cbfc434f50c8a9ce7068af09d0))
* **semantic:** model zsh always cleanup reachability ([#852](https://github.com/ewhauser/shuck/issues/852)) ([4c57526](https://github.com/ewhauser/shuck/commit/4c5752637744587b8a197d54726d887fdf0a9332))
* **semantic:** model zsh by-name helper operands ([#858](https://github.com/ewhauser/shuck/issues/858)) ([c5b896e](https://github.com/ewhauser/shuck/commit/c5b896e2ffbaf6d41d86ab3d8b855a18ef2ce2fa))
* **semantic:** model zsh pipeline tail scope ([#868](https://github.com/ewhauser/shuck/issues/868)) ([61cca0f](https://github.com/ewhauser/shuck/commit/61cca0f7050f0371373f45e18b80fedd074d23c6))
* **semantic:** model zsh predefined runtime names ([#795](https://github.com/ewhauser/shuck/issues/795)) ([c54a327](https://github.com/ewhauser/shuck/commit/c54a3273dc44e4ce93bce2a90772f76d1ad7a292))
* **semantic:** preinitialize Bash identity and clock variables ([#1385](https://github.com/ewhauser/shuck/issues/1385)) ([880d082](https://github.com/ewhauser/shuck/commit/880d082c486fccfafa414354decf522bb1f120df))
* **semantic:** recognize compsys parameters in zsh completion files ([#1396](https://github.com/ewhauser/shuck/issues/1396)) ([272a955](https://github.com/ewhauser/shuck/commit/272a955d51ca86bd4730438a42ef7bbe2edca1c6))
* **semantic:** resolve alias function flow ([#714](https://github.com/ewhauser/shuck/issues/714)) ([a868986](https://github.com/ewhauser/shuck/commit/a868986a70b2b3119de02d7c73780d4e7dc4de36))
* **server:** cache resolved project settings ([#823](https://github.com/ewhauser/shuck/issues/823)) ([73ce2a4](https://github.com/ewhauser/shuck/commit/73ce2a47efa12032b6bbf62d4cd2ad231590614e))
* **server:** exit cleanly when LSP client disconnects ([#1158](https://github.com/ewhauser/shuck/issues/1158)) ([11c7c52](https://github.com/ewhauser/shuck/commit/11c7c52f556f31a31f4d7091b00de96e7689845e))
* **server:** harden LSP workspace indexing and stop per-keystroke full rebuilds ([#1326](https://github.com/ewhauser/shuck/issues/1326)) ([c3b14f8](https://github.com/ewhauser/shuck/commit/c3b14f8c448560a5d229c32ba0b32d4f0e106fd9))
* **server:** honor lint.source-paths ([#1341](https://github.com/ewhauser/shuck/issues/1341)) ([4646189](https://github.com/ewhauser/shuck/commit/4646189b004b7d81746cc7aa3ffc491623208dc5))
* **server:** preserve call hierarchy definition identity ([#1221](https://github.com/ewhauser/shuck/issues/1221)) ([abed563](https://github.com/ewhauser/shuck/commit/abed563afe79a66d83112380c481747276d6e434))
* **server:** preserve local function definitions ([#1285](https://github.com/ewhauser/shuck/issues/1285)) ([33096c7](https://github.com/ewhauser/shuck/commit/33096c77f325c4d94667aabade70b38e83d22c9b))
* **server:** resolve current-file source anchors ([#1273](https://github.com/ewhauser/shuck/issues/1273)) ([de286ae](https://github.com/ewhauser/shuck/commit/de286ae222f7abcc49adce695b3ce7330500f20f))
* **server:** resolve sourced calls in call hierarchy preparation ([#1198](https://github.com/ewhauser/shuck/issues/1198)) ([755a502](https://github.com/ewhauser/shuck/commit/755a502460d573767f6803b5df427d980eb4573f))
* **server:** send fallback tracing to stderr ([#1404](https://github.com/ewhauser/shuck/issues/1404)) ([1c7e546](https://github.com/ewhauser/shuck/commit/1c7e5461781d118b98fbab5092f1ce1c75a3f697))
* **server:** use position accessors in sourced hover ([#1237](https://github.com/ewhauser/shuck/issues/1237)) ([1909a4b](https://github.com/ewhauser/shuck/commit/1909a4bd4fca0867301c697f15199ed24fca9ef7))
* website install instructions ([#778](https://github.com/ewhauser/shuck/issues/778)) ([69315f6](https://github.com/ewhauser/shuck/commit/69315f6314c6d488b6d4f4e2a3dbe61ce8d3658c))
* **zsh:** honor explicit pattern expansion ([#867](https://github.com/ewhauser/shuck/issues/867)) ([c953f34](https://github.com/ewhauser/shuck/commit/c953f34546e4dc06d29e9103cf517450b589de98))
* **zsh:** model core runtime and completion outputs ([#942](https://github.com/ewhauser/shuck/issues/942)) ([011a513](https://github.com/ewhauser/shuck/commit/011a513863d493fba11bbba1c05ce651e0cd53d5))
* **zsh:** model more core runtime parameters ([#945](https://github.com/ewhauser/shuck/issues/945)) ([c6edabe](https://github.com/ewhauser/shuck/commit/c6edabe953e3c9974adf25669f505cdc19cf7f65))
* **zsh:** preserve zinit associative array semantics ([#950](https://github.com/ewhauser/shuck/issues/950)) ([481f34e](https://github.com/ewhauser/shuck/commit/481f34ea79a0f9a9dc4413b2b9a436e3682510f0))
* **zsh:** recognize integer declarations ([#857](https://github.com/ewhauser/shuck/issues/857)) ([28957e6](https://github.com/ewhauser/shuck/commit/28957e685b5c33a9fd92a7e3d76ce30c35a54bf9))
* **zsh:** resolve plugin framework sources ([#946](https://github.com/ewhauser/shuck/issues/946)) ([e277cf0](https://github.com/ewhauser/shuck/commit/e277cf02d53c8c628decf71a17fe0076547de2e4))


### Performance

* **ast:** add ASCII fast path to Position::advanced_by ([#718](https://github.com/ewhauser/shuck/issues/718)) ([639c717](https://github.com/ewhauser/shuck/commit/639c7174c0a429eaa929d9b5f081b4b1ca6029ea))
* **ast:** box fat AST enum payloads ([#1229](https://github.com/ewhauser/shuck/issues/1229)) ([2725413](https://github.com/ewhauser/shuck/commit/27254137cb9a2bc639846d743b9c6e77f73d3364))
* **ast:** inline the hot span-slice path ([#1224](https://github.com/ewhauser/shuck/issues/1224)) ([df4402e](https://github.com/ewhauser/shuck/commit/df4402ef47a61337821082ab30934d69c1b375c1))
* **ast:** single-pass Position::advanced_by ([#750](https://github.com/ewhauser/shuck/issues/750)) ([d71e87d](https://github.com/ewhauser/shuck/commit/d71e87da075cd7f67c21aaa97b5cd5c22417332a))
* **ast:** store source positions as u32 ([#1230](https://github.com/ewhauser/shuck/issues/1230)) ([541db1b](https://github.com/ewhauser/shuck/commit/541db1b083cfd0202a57a8ce7b4836d14c4502e1))
* cut ~18% of linter allocations on large fixtures ([#745](https://github.com/ewhauser/shuck/issues/745)) ([2a8898b](https://github.com/ewhauser/shuck/commit/2a8898bce0e75e7a443effd860b7b35b40927de0))
* cut allocation churn across parse, semantic, and fact building ([#1201](https://github.com/ewhauser/shuck/issues/1201)) ([f82a331](https://github.com/ewhauser/shuck/commit/f82a331a7270ce182ae2a098cba717f36959e6fc))
* **formatter:** build layout facts bottom-up ([#1086](https://github.com/ewhauser/shuck/issues/1086)) ([b60c6cc](https://github.com/ewhauser/shuck/commit/b60c6cc540d19e5500c7b0a87932927e339b67cb))
* **formatter:** cache compound close spans ([#1109](https://github.com/ewhauser/shuck/issues/1109)) ([8ad98f7](https://github.com/ewhauser/shuck/commit/8ad98f7da213e434ed91432be0f8ac7a45541ac6))
* **formatter:** parallelize file formatting ([#1065](https://github.com/ewhauser/shuck/issues/1065)) ([907aef7](https://github.com/ewhauser/shuck/commit/907aef73d685d703d7cca85ada46f6bc52765f09))
* **formatter:** reduce corpus allocations ([#1097](https://github.com/ewhauser/shuck/issues/1097)) ([d9421e7](https://github.com/ewhauser/shuck/commit/d9421e7d33c0938a940c704894462ec8c6da8c4b))
* **formatter:** reuse facts in render paths ([#1111](https://github.com/ewhauser/shuck/issues/1111)) ([4c4a5df](https://github.com/ewhauser/shuck/commit/4c4a5dfa0cb29c9bfddc395a308d7571ae31d73f))
* **indexer:** index expansion brace edges to drop two whole-source scans ([#983](https://github.com/ewhauser/shuck/issues/983)) ([89d72b0](https://github.com/ewhauser/shuck/commit/89d72b09ee6775f8c5a1bade00b54fde67253835))
* **linter:** avoid quadratic zsh reset flow lookup ([#885](https://github.com/ewhauser/shuck/issues/885)) ([f63afaf](https://github.com/ewhauser/shuck/commit/f63afaf395f19f4af4458011f5889087ce90472e))
* **linter:** binary-search commands contained in pipeline span ([#723](https://github.com/ewhauser/shuck/issues/723)) ([242b837](https://github.com/ewhauser/shuck/commit/242b837746fe7883c9f11600f286c56685651f96))
* **linter:** binary-search zsh option snapshots, skip ASCII smart-quote scan ([#774](https://github.com/ewhauser/shuck/issues/774)) ([333e829](https://github.com/ewhauser/shuck/commit/333e82922f070acc37676c91008e711d75610ed3))
* **linter:** borrow list segment assignment target from source ([#721](https://github.com/ewhauser/shuck/issues/721)) ([9d1c424](https://github.com/ewhauser/shuck/commit/9d1c424f047a7907e098bd72752dfde914659e7c))
* **linter:** borrow pipeline segment names from source ([#719](https://github.com/ewhauser/shuck/issues/719)) ([d70e7f5](https://github.com/ewhauser/shuck/commit/d70e7f506bc672f3ece5d75a54dcb9c0d7d21617))
* **linter:** cache ambient contract signals ([#905](https://github.com/ewhauser/shuck/issues/905)) ([6e1a3d6](https://github.com/ewhauser/shuck/commit/6e1a3d6e1153f402369bd0134a78ff9d624d329f))
* **linter:** cache enclosing function scope on CommandFact ([#979](https://github.com/ewhauser/shuck/issues/979)) ([4c47e7b](https://github.com/ewhauser/shuck/commit/4c47e7bba4705b8ef4a93edee7752b446d1a6f18))
* **linter:** cache S001 terminal-flow checks ([#1113](https://github.com/ewhauser/shuck/issues/1113)) ([1cf6571](https://github.com/ewhauser/shuck/commit/1cf6571e61170a7c0617384de6bfea0fb3f625e6))
* **linter:** collapse parameter expansion classification into one walk ([#854](https://github.com/ewhauser/shuck/issues/854)) ([ff17a59](https://github.com/ewhauser/shuck/commit/ff17a593044ee72b8f20f71ef9f0ba8ca4d8d898))
* **linter:** collect fork-bomb self-pipes once ([#1225](https://github.com/ewhauser/shuck/issues/1225)) ([17c5f2e](https://github.com/ewhauser/shuck/commit/17c5f2e8ef5bd05ca7fc21e6445127e51037226d))
* **linter:** cut facts allocation blocks with SmallVec and BitVec ([#751](https://github.com/ewhauser/shuck/issues/751)) ([a75ca4d](https://github.com/ewhauser/shuck/commit/a75ca4d8941e5252bfbef6705557377feb75934f))
* **linter:** cut three lint-time hotspots on large zsh files ([#771](https://github.com/ewhauser/shuck/issues/771)) ([d8c656c](https://github.com/ewhauser/shuck/commit/d8c656cdc4d425977a039d8319775a7f1169fc1b))
* **linter:** drop dead escaped-template traversal scan ([#988](https://github.com/ewhauser/shuck/issues/988)) ([cedd9bb](https://github.com/ewhauser/shuck/commit/cedd9bb2f775ce75c09bedc59bd0a1f8d6dc601d))
* **linter:** drop densify-then-compact pass in LinterFactsBuilder ([#753](https://github.com/ewhauser/shuck/issues/753)) ([3933742](https://github.com/ewhauser/shuck/commit/39337420bd2cf7220cfa26f41d4716a39a7ac288))
* **linter:** eliminate quadratic completion-registration scans ([#1218](https://github.com/ewhauser/shuck/issues/1218)) ([2361882](https://github.com/ewhauser/shuck/commit/2361882453f19aa5ea46a10512c7cf5f036acd7b))
* **linter:** fuse substitution-input walkers into one pass ([#976](https://github.com/ewhauser/shuck/issues/976)) ([d9372ee](https://github.com/ewhauser/shuck/commit/d9372ee0a90913750bc9e43a226dc438ee691848))
* **linter:** fuse zsh array fanout analysis ([#1169](https://github.com/ewhauser/shuck/issues/1169)) ([d7a2d12](https://github.com/ewhauser/shuck/commit/d7a2d129a40fd84a5069c5aa04258081b4ca0edd))
* **linter:** hoist array-like name lookup out of word fact loop ([#847](https://github.com/ewhauser/shuck/issues/847)) ([4955e78](https://github.com/ewhauser/shuck/commit/4955e781ebc29e76983bd0b50a388aea3aade2ef))
* **linter:** hoist substitution-occurrence collection into pass 1 ([#977](https://github.com/ewhauser/shuck/issues/977)) ([7959ed7](https://github.com/ewhauser/shuck/commit/7959ed7d752eb374a79579d13b30ede89a128f35))
* **linter:** index assignment-value target spans for misspelling rule ([#769](https://github.com/ewhauser/shuck/issues/769)) ([8ba2b4a](https://github.com/ewhauser/shuck/commit/8ba2b4ac4d575c5f1b6d75fc79c0746305da43d1))
* **linter:** index backtick command containment ([#870](https://github.com/ewhauser/shuck/issues/870)) ([5601ad1](https://github.com/ewhauser/shuck/commit/5601ad1b0826447c748b5c7899f0c3744aa1ab30))
* **linter:** index C063 cutoff candidates ([#1173](https://github.com/ewhauser/shuck/issues/1173)) ([b94d17a](https://github.com/ewhauser/shuck/commit/b94d17aa0b470f2431a17eaec599bbfff1f1946c))
* **linter:** index C063 file-wide scans instead of repeating them ([#1219](https://github.com/ewhauser/shuck/issues/1219)) ([be4599a](https://github.com/ewhauser/shuck/commit/be4599a6fd832a945d514efaabbb7bef218745a0))
* **linter:** index compound-assignment values by occurrence id ([#974](https://github.com/ewhauser/shuck/issues/974)) ([8a38dea](https://github.com/ewhauser/shuck/commit/8a38dea7df5a850d1e1804df802e90fb40d53e33))
* **linter:** index parameter operand word facts ([#987](https://github.com/ewhauser/shuck/issues/987)) ([0b2219f](https://github.com/ewhauser/shuck/commit/0b2219fedfc0742168f194d609cac2dcebe3cf0a))
* **linter:** index statement spans for pipeline fact lookups ([#1226](https://github.com/ewhauser/shuck/issues/1226)) ([50df2f8](https://github.com/ewhauser/shuck/commit/50df2f8ef98ad89e9da8e15eb1225c55f33e33a5))
* **linter:** narrow zsh array fanout value-flow checks ([#990](https://github.com/ewhauser/shuck/issues/990)) ([c7f20bb](https://github.com/ewhauser/shuck/commit/c7f20bb442f1184f7b6fa9dd38729d61a88679ee))
* **linter:** pre-size word fact collections ([#1174](https://github.com/ewhauser/shuck/issues/1174)) ([7d346f5](https://github.com/ewhauser/shuck/commit/7d346f5099c6aa00782569898464e6cbe82db93f))
* **linter:** precompute pending-until depths for parse-diagnostic checks ([#772](https://github.com/ewhauser/shuck/issues/772)) ([03ce0c5](https://github.com/ewhauser/shuck/commit/03ce0c5786cedde4ab4c4195cb6f4c8984ba2921))
* **linter:** reduce nonpersistent assignment scans ([#909](https://github.com/ewhauser/shuck/issues/909)) ([e28daeb](https://github.com/ewhauser/shuck/commit/e28daeb303f4c51f4ebf101f70f70b3767c80879))
* **linter:** reduce repeated fact construction work ([#1279](https://github.com/ewhauser/shuck/issues/1279)) ([d39e459](https://github.com/ewhauser/shuck/commit/d39e45979bc8e3c49fbcb191b331d400c6867403))
* **linter:** reuse cached SemanticAnalysis in word fact array fanout ([#848](https://github.com/ewhauser/shuck/issues/848)) ([15b1932](https://github.com/ewhauser/shuck/commit/15b19323575b0e69b856769d2a9b96b2c2176a5e))
* **linter:** reuse indexed backtick substitution spans ([#985](https://github.com/ewhauser/shuck/issues/985)) ([e5c4fe3](https://github.com/ewhauser/shuck/commit/e5c4fe35074e5344df2d08166914c0205fa61a6f))
* **linter:** reuse semantic body indexes for arithmetic scans ([#734](https://github.com/ewhauser/shuck/issues/734)) ([e1dcca2](https://github.com/ewhauser/shuck/commit/e1dcca26b6d2cb9420b0778bdb38db933ac71076))
* **linter:** reuse semantic command body indexes ([#733](https://github.com/ewhauser/shuck/issues/733)) ([1f74c9c](https://github.com/ewhauser/shuck/commit/1f74c9c537355de337333892e3f9d19c3a3a2ed5))
* **linter:** reuse semantic visits for substitution candidates ([#737](https://github.com/ewhauser/shuck/issues/737)) ([c21ce95](https://github.com/ewhauser/shuck/commit/c21ce9528afc8a2a57e62a901652b91625f0ea99))
* **linter:** scan command-leading words at byte level ([#770](https://github.com/ewhauser/shuck/issues/770)) ([e0216e2](https://github.com/ewhauser/shuck/commit/e0216e25094478a1ffea09caa9454c1f17ee42ab))
* **linter:** skip array-like dataflow walk for uniform names ([#975](https://github.com/ewhauser/shuck/issues/975)) ([53e1118](https://github.com/ewhauser/shuck/commit/53e1118ee391561b4b4a7d85f04ee53b7d47b5af))
* **linter:** skip non-$ bytes in parameter expansion edge scan ([#980](https://github.com/ewhauser/shuck/issues/980)) ([65d7517](https://github.com/ewhauser/shuck/commit/65d75171bf145f6950b5288f69613940e23d48ed))
* **linter:** speed up zsh array fanout facts ([#910](https://github.com/ewhauser/shuck/issues/910)) ([6103f4b](https://github.com/ewhauser/shuck/commit/6103f4b36c41b6e0c7a73e6b8bee03cdcbebdb4f))
* **linter:** stream parse-diagnostic shell-like words ([#768](https://github.com/ewhauser/shuck/issues/768)) ([51decde](https://github.com/ewhauser/shuck/commit/51decde79f9583b191e78902168204fb3abade25))
* **linter:** trim possible-variable-misspelling lookup hotspots ([#777](https://github.com/ewhauser/shuck/issues/777)) ([f7dd4b9](https://github.com/ewhauser/shuck/commit/f7dd4b9c20431278a4f08e36de0103cb2b0fc557))
* **linter:** use line index for parse-diagnostic span lookups ([#765](https://github.com/ewhauser/shuck/issues/765)) ([98bb635](https://github.com/ewhauser/shuck/commit/98bb635bbaa784b7fc2dae4ba213ba8eb737e41c))
* micro-optimizations ([#873](https://github.com/ewhauser/shuck/issues/873)) ([d2bdeac](https://github.com/ewhauser/shuck/commit/d2bdeacf6fbcca71e625605ad8cd1a0a06929328))
* **parser:** box fat WordPart variant payloads ([#869](https://github.com/ewhauser/shuck/issues/869)) ([c865d5a](https://github.com/ewhauser/shuck/commit/c865d5a19f68a81d793b989b369cd1a484e97a4e))
* **parser:** inline ZshOptionState::merge field assignments ([#856](https://github.com/ewhauser/shuck/issues/856)) ([de32d34](https://github.com/ewhauser/shuck/commit/de32d3424978687deed21a02781947c19e825ef8))
* **parser:** short-circuit pure-literal source-backed words ([#748](https://github.com/ewhauser/shuck/issues/748)) ([550e588](https://github.com/ewhauser/shuck/commit/550e58878eaa717a88c5f42edfe8a3c093a84b32))
* **parser:** skip zsh glob word probe on non-zsh Word tokens ([#749](https://github.com/ewhauser/shuck/issues/749)) ([c6080d3](https://github.com/ewhauser/shuck/commit/c6080d39cb3ba2c596d2361973a8d6531f104986))
* **parser:** watermark append-only fields in ParserCheckpoint ([#755](https://github.com/ewhauser/shuck/issues/755)) ([d7736af](https://github.com/ewhauser/shuck/commit/d7736afcc439ed64ba868ceae6219d575f821905))
* reduce zsh runtime and C063 overhead ([#901](https://github.com/ewhauser/shuck/issues/901)) ([f1e3e86](https://github.com/ewhauser/shuck/commit/f1e3e8606fda9d042db3c30e514baf8759f098fd))
* **semantic:** answer scope_at from a flat segment table ([#1222](https://github.com/ewhauser/shuck/issues/1222)) ([497dd8b](https://github.com/ewhauser/shuck/commit/497dd8b3fa36f120fa8f27750efacf792552ee1d))
* **semantic:** avoid condition context rescans ([#731](https://github.com/ewhauser/shuck/issues/731)) ([388c9d5](https://github.com/ewhauser/shuck/commit/388c9d5bf902a93cade0dfb5c16bf97ba11a127c))
* **semantic:** cache zsh runtime function summaries ([#891](https://github.com/ewhauser/shuck/issues/891)) ([5375c44](https://github.com/ewhauser/shuck/commit/5375c445833abf47c76173dfcb2ddc71fa9eab89))
* **semantic:** hoist escaped-template scan to per-word ([#716](https://github.com/ewhauser/shuck/issues/716)) ([495cae1](https://github.com/ewhauser/shuck/commit/495cae17375a5abbef27af7754d676125adb710b))
* **semantic:** index callees by enclosing function in call graph BFS ([#715](https://github.com/ewhauser/shuck/issues/715)) ([0c5c7e3](https://github.com/ewhauser/shuck/commit/0c5c7e3f9e1697544c14ecd5b35ce83d423c6904))
* **semantic:** pre-size zsh option analysis caches ([#908](https://github.com/ewhauser/shuck/issues/908)) ([547be8f](https://github.com/ewhauser/shuck/commit/547be8f91df2161caef17950a0d91185192161b2))
* **semantic:** reuse recorded command info in flow analysis ([#1171](https://github.com/ewhauser/shuck/issues/1171)) ([f67de43](https://github.com/ewhauser/shuck/commit/f67de43fbd29d1c1e9f32ae1465359a5ef09c3f1))
* **semantic:** skip unnecessary helper summary work ([#978](https://github.com/ewhauser/shuck/issues/978)) ([04b05a8](https://github.com/ewhauser/shuck/commit/04b05a86c303237f9b20025a88569ec0640885fd))
* **semantic:** slim the unused-assignment dataflow ([#1227](https://github.com/ewhauser/shuck/issues/1227)) ([82f68e6](https://github.com/ewhauser/shuck/commit/82f68e609c62973a52f9a476421e54804fe0285d))
* **semantic:** speed up semantic model construction ([#1202](https://github.com/ewhauser/shuck/issues/1202)) ([2d94004](https://github.com/ewhauser/shuck/commit/2d940045ba42a8e02c5d4ad5713462c5a003c070))
* **semantic:** use dense visited bitset for cfg reachability DFS ([#713](https://github.com/ewhauser/shuck/issues/713)) ([35b370e](https://github.com/ewhauser/shuck/commit/35b370e1a86ca5d617fbc32bee9b31e8fc6ae140))
* **server:** stop re-linting per diagnostic line and harden LSP state handling ([#1325](https://github.com/ewhauser/shuck/issues/1325)) ([eeb1db7](https://github.com/ewhauser/shuck/commit/eeb1db71b9ff8196f1752667fbdf5ed2a74c1bd5))
* stop rebuilding substring searchers in hot scans ([#1220](https://github.com/ewhauser/shuck/issues/1220)) ([93bafc4](https://github.com/ewhauser/shuck/commit/93bafc46b0039e254fbb3fa6bc7ef8f4108676fb))


### Reverts

* **linter:** roll back C162 extra masked returns ([#1054](https://github.com/ewhauser/shuck/issues/1054)) ([e25292a](https://github.com/ewhauser/shuck/commit/e25292a5c0cf4eb1c9416ee3fa669969fbdf4ff8))


### Documentation

* add ambient contracts spec ([#961](https://github.com/ewhauser/shuck/issues/961)) ([a4981a5](https://github.com/ewhauser/shuck/commit/a4981a5a07a6b0bfbe7ada59231d7bbc113532fe))
* bump pre-commit rev pins to v0.0.38 ([#962](https://github.com/ewhauser/shuck/issues/962)) ([46bcfa0](https://github.com/ewhauser/shuck/commit/46bcfa0b44a241ee2931b9ab2a9ea652f0897b62))
* correct Homebrew install command ([#1255](https://github.com/ewhauser/shuck/issues/1255)) ([69d2d28](https://github.com/ewhauser/shuck/commit/69d2d289d1be7b9c6bbb3002ee41421779a6d1db))
* document GitHub Action ([#1168](https://github.com/ewhauser/shuck/issues/1168)) ([f79bf97](https://github.com/ewhauser/shuck/commit/f79bf97507839761997d094220fc2820003b1e8e))
* mention LSP editor integration ([#881](https://github.com/ewhauser/shuck/issues/881)) ([05e5aad](https://github.com/ewhauser/shuck/commit/05e5aad134c26967f2c32207ba1bcac7595869ff))
* present shuck as lint, format, and server tool ([#1058](https://github.com/ewhauser/shuck/issues/1058)) ([cded150](https://github.com/ewhauser/shuck/commit/cded150d9a11760a43bfe9af5a190aa010b03465))
* refresh AGENTS.md and README to match the workspace ([#1338](https://github.com/ewhauser/shuck/issues/1338)) ([f5e26ef](https://github.com/ewhauser/shuck/commit/f5e26ef80231d79f6a51bb9d9811b06fc016a614))
* **rules:** spec Google Shell Style rules and stub metadata ([#784](https://github.com/ewhauser/shuck/issues/784)) ([84556b4](https://github.com/ewhauser/shuck/commit/84556b498747876de6d5f1cb11dfa5aa7634bbcd))
* **semantic:** document shuck-semantic public API ([#744](https://github.com/ewhauser/shuck/issues/744)) ([a4cf093](https://github.com/ewhauser/shuck/commit/a4cf09351b9c24150b8dbe9c6f881e459c5d4d15))
* **server:** document LSP capability scope ([#1195](https://github.com/ewhauser/shuck/issues/1195)) ([116853c](https://github.com/ewhauser/shuck/commit/116853cc4df9d7a71ac4decab6b356d177bc207f))
* **server:** document sourced call hierarchy preparation ([#1200](https://github.com/ewhauser/shuck/issues/1200)) ([8058588](https://github.com/ewhauser/shuck/commit/805858866718668253ee286397d21d1ed46ca894))
* specify LSP editor features ([#1044](https://github.com/ewhauser/shuck/issues/1044)) ([edad630](https://github.com/ewhauser/shuck/commit/edad6305605190067d47a438b55baafc87038680))
* specify option-sensitive facts ([#817](https://github.com/ewhauser/shuck/issues/817)) ([d7617a3](https://github.com/ewhauser/shuck/commit/d7617a3234e69d58e89839ec26f8ec339df79dbf))
* **specs:** add 018 language server spec ([#797](https://github.com/ewhauser/shuck/issues/797)) ([af039f4](https://github.com/ewhauser/shuck/commit/af039f48ee8330c57abdfa66b9b83eb3ccfde421))
* **specs:** add zsh plugin resolution design ([#943](https://github.com/ewhauser/shuck/issues/943)) ([2a43354](https://github.com/ewhauser/shuck/commit/2a43354efdd979155a9a2c334f43be5c98fd9aa0))
* tighten public API docs boundaries ([#1037](https://github.com/ewhauser/shuck/issues/1037)) ([9fe5fa2](https://github.com/ewhauser/shuck/commit/9fe5fa23a5ab131f06683ce144263ce803aeee8d))
* **website:** add editor integration guide ([#824](https://github.com/ewhauser/shuck/issues/824)) ([658eec5](https://github.com/ewhauser/shuck/commit/658eec5ebb41e215d7bdfb3f7094993e50accc0f))
* **website:** add shuck run guide ([#793](https://github.com/ewhauser/shuck/issues/793)) ([ede00a9](https://github.com/ewhauser/shuck/commit/ede00a958e848b6bb836cdc8213292e55abda350))


### Refactor

* **ast:** share raw shell scanner ([#1080](https://github.com/ewhauser/shuck/issues/1080)) ([c2eab35](https://github.com/ewhauser/shuck/commit/c2eab35efeb5b3d8c13c34230ee1424815bde373))
* **config:** extract shared shuck-config crate ([#814](https://github.com/ewhauser/shuck/issues/814)) ([cfa1e98](https://github.com/ewhauser/shuck/commit/cfa1e98ab98e8f279bf0d7905df6cf5d9c411b13))
* **config:** share settings resolution across CLI, LSP, and WASM ([#1340](https://github.com/ewhauser/shuck/issues/1340)) ([f5449cf](https://github.com/ewhauser/shuck/commit/f5449cfbcfc17af7d17e48d1732ab14c667d3cd4))
* **formatter:** add layout plans ([#1101](https://github.com/ewhauser/shuck/issues/1101)) ([076dd71](https://github.com/ewhauser/shuck/commit/076dd71dedb8161fc5593455cc8ff01ed2117073))
* **formatter:** centralize raw shell syntax helpers ([#1085](https://github.com/ewhauser/shuck/issues/1085)) ([0313c66](https://github.com/ewhauser/shuck/commit/0313c66f64ab608325d7b8dbb17a9e03a5ba26de))
* **formatter:** centralize raw source inspection ([#1095](https://github.com/ewhauser/shuck/issues/1095)) ([ea843ac](https://github.com/ewhauser/shuck/commit/ea843ac411429d3d079d1bfe4811666d5485c488))
* **formatter:** consolidate AST walking ([#1073](https://github.com/ewhauser/shuck/issues/1073)) ([9f400de](https://github.com/ewhauser/shuck/commit/9f400decbe1bdae837bd46ae21988a6008c46719))
* **formatter:** consolidate comment planning ([#1102](https://github.com/ewhauser/shuck/issues/1102)) ([ba3308b](https://github.com/ewhauser/shuck/commit/ba3308baf68dc9094cd7a57a1b0f40f65b2890fd))
* **formatter:** deduplicate layout classification ([#1106](https://github.com/ewhauser/shuck/issues/1106)) ([687589d](https://github.com/ewhauser/shuck/commit/687589dec6b7b75a931977e5d87a0eef775786e0))
* **formatter:** finish compound body site bounds ([#1105](https://github.com/ewhauser/shuck/issues/1105)) ([ef501dd](https://github.com/ewhauser/shuck/commit/ef501ddb52b8aa3e46b42b0a501bf773334b00f9))
* **formatter:** make render sinks type-safe ([#1077](https://github.com/ewhauser/shuck/issues/1077)) ([d72206b](https://github.com/ewhauser/shuck/commit/d72206b4d21f48a9f172d63a82dfd096c6c0fdee))
* **formatter:** move format cases out of lib ([#1071](https://github.com/ewhauser/shuck/issues/1071)) ([4e1354e](https://github.com/ewhauser/shuck/commit/4e1354e57574624694e5bc229ac63b7e619245fe))
* **formatter:** move layout facts into formatter facts ([#1075](https://github.com/ewhauser/shuck/issues/1075)) ([5644800](https://github.com/ewhauser/shuck/commit/5644800c1d42a3e3a8856306a1c0c10561924c57))
* **formatter:** move render classifications into facts ([#1079](https://github.com/ewhauser/shuck/issues/1079)) ([2e86ae3](https://github.com/ewhauser/shuck/commit/2e86ae3fa50c4e41832a59fbf8433cbf510bd763))
* **formatter:** reduce source scan cloning ([#1107](https://github.com/ewhauser/shuck/issues/1107)) ([a99e83e](https://github.com/ewhauser/shuck/commit/a99e83e7794278fbd51b792ee7d7be596b335e37))
* **formatter:** remove generic format crate ([#1070](https://github.com/ewhauser/shuck/issues/1070)) ([464bc96](https://github.com/ewhauser/shuck/commit/464bc96bc39aa135492c86ca6784ea0d35979f9b))
* **formatter:** require render context facts ([#1089](https://github.com/ewhauser/shuck/issues/1089)) ([2c1f5e7](https://github.com/ewhauser/shuck/commit/2c1f5e7c987463e7dcddca097f5dee4dc76b7716))
* **formatter:** reuse indexer facts ([#1069](https://github.com/ewhauser/shuck/issues/1069)) ([6fc653f](https://github.com/ewhauser/shuck/commit/6fc653f18a7c78357b0dffc6381c3f04eacc503c))
* **formatter:** separate if layout selection ([#1087](https://github.com/ewhauser/shuck/issues/1087)) ([cf49f79](https://github.com/ewhauser/shuck/commit/cf49f79a450371d95dff5582030f2ab2e1063ddd))
* **formatter:** share compound body site logic ([#1096](https://github.com/ewhauser/shuck/issues/1096)) ([78d34b2](https://github.com/ewhauser/shuck/commit/78d34b2e332d864eadb8354f0a654e9a47c27eb1))
* **formatter:** share parse resolution flow ([#1092](https://github.com/ewhauser/shuck/issues/1092)) ([257a0bd](https://github.com/ewhauser/shuck/commit/257a0bdb547fc83bb959cf0739334d6898e3f12d))
* **formatter:** share raw shell block normalizer ([#1099](https://github.com/ewhauser/shuck/issues/1099)) ([d69d5f2](https://github.com/ewhauser/shuck/commit/d69d5f2ba0cbf419d0c1858cd4c8005b854dfde4))
* **formatter:** share raw shell scanner ([#1078](https://github.com/ewhauser/shuck/issues/1078)) ([3a062e2](https://github.com/ewhauser/shuck/commit/3a062e2f41b16b81219f3c76f668f3e7167ad9c1))
* **formatter:** simplify rewrites in one pass ([#1068](https://github.com/ewhauser/shuck/issues/1068)) ([217f52c](https://github.com/ewhauser/shuck/commit/217f52c8de5d5d81841fa9ea6f612b7ee1697e12))
* **formatter:** split command helpers by responsibility ([#1094](https://github.com/ewhauser/shuck/issues/1094)) ([5f7e3b5](https://github.com/ewhauser/shuck/commit/5f7e3b5cd2861876d925f78d674c594c2688d303))
* **formatter:** split formatter facts domains ([#1110](https://github.com/ewhauser/shuck/issues/1110)) ([14ac2da](https://github.com/ewhauser/shuck/commit/14ac2dacc2118fe56cd731bfe4a11789ce913467))
* **formatter:** split render plan layer ([#1112](https://github.com/ewhauser/shuck/issues/1112)) ([6cc2913](https://github.com/ewhauser/shuck/commit/6cc29137f016c1b9f1825c89f2e8290cac729473))
* **formatter:** split stream formatter renderers ([#1072](https://github.com/ewhauser/shuck/issues/1072)) ([afb327f](https://github.com/ewhauser/shuck/commit/afb327f0776763129738ab4c899d8dc8170ac4a7))
* **formatter:** split streaming helper modules ([#1091](https://github.com/ewhauser/shuck/issues/1091)) ([ac9bf6d](https://github.com/ewhauser/shuck/commit/ac9bf6d32dce07a1df0e200594a372f5346c9179))
* **formatter:** split visitor traversal modules ([#1082](https://github.com/ewhauser/shuck/issues/1082)) ([47aceef](https://github.com/ewhauser/shuck/commit/47aceeff70b0bbb9b26ffba3bdbed09d6b9c6518))
* **formatter:** split word formatter by domain ([#1084](https://github.com/ewhauser/shuck/issues/1084)) ([a1ac013](https://github.com/ewhauser/shuck/commit/a1ac013ba65de38b0f1c8c275d357ab74dd55670))
* **formatter:** split word render decisions ([#1108](https://github.com/ewhauser/shuck/issues/1108)) ([4b27e3b](https://github.com/ewhauser/shuck/commit/4b27e3bb88a3f0e587cb6e9ff1f0ea4ee5a3b192))
* **formatter:** table-drive fragment emission ([#1104](https://github.com/ewhauser/shuck/issues/1104)) ([50fc42b](https://github.com/ewhauser/shuck/commit/50fc42b97c8c999db37b30c37ead85bd63a88468))
* **formatter:** unify comment attachment model ([#1074](https://github.com/ewhauser/shuck/issues/1074)) ([99dbf42](https://github.com/ewhauser/shuck/commit/99dbf42f765b3656f6043f928cf9b856b41bb355))
* **formatter:** unify facts and layout pass ([#1100](https://github.com/ewhauser/shuck/issues/1100)) ([3a4263c](https://github.com/ewhauser/shuck/commit/3a4263c98aea9cc73feae9bb20a9c203639fe87a))
* **formatter:** unify formatter fact layout pass ([#1093](https://github.com/ewhauser/shuck/issues/1093)) ([492b6d2](https://github.com/ewhauser/shuck/commit/492b6d226ac40d8efcd9baa3e3f8aedc3602030d))
* **formatter:** use explicit render context ([#1090](https://github.com/ewhauser/shuck/issues/1090)) ([73faca3](https://github.com/ewhauser/shuck/commit/73faca36e78730445c17e0ba4ddb2a86acf61994))
* **formatter:** use structural close delimiters ([#1103](https://github.com/ewhauser/shuck/issues/1103)) ([89c685a](https://github.com/ewhauser/shuck/commit/89c685afc6ec404419895fc74c59682e8a6a8725))
* **linter:** add remaining option-sensitive facts ([#825](https://github.com/ewhauser/shuck/issues/825)) ([5a8f3b4](https://github.com/ewhauser/shuck/commit/5a8f3b4348c3d9c091ead773aa90c0bd3d62945c))
* **linter:** add semantic command topology ([#764](https://github.com/ewhauser/shuck/issues/764)) ([467e29d](https://github.com/ewhauser/shuck/commit/467e29d3dd0279b24ff9845465a3c583fbfd99a6))
* **linter:** consolidate fact topology helpers ([#766](https://github.com/ewhauser/shuck/issues/766)) ([7622a77](https://github.com/ewhauser/shuck/commit/7622a7708a29861b8fd9bba05bd7f11838c1f1d3))
* **linter:** consolidate offset-to-position lookups behind Locator ([#767](https://github.com/ewhauser/shuck/issues/767)) ([719de41](https://github.com/ewhauser/shuck/commit/719de41dc010c0cbfe500852502db8b91766c0bb))
* **linter:** deny wildcard enum matches in rules ([#820](https://github.com/ewhauser/shuck/issues/820)) ([9dae7e2](https://github.com/ewhauser/shuck/commit/9dae7e20a6b39b46c43d9ba49546facb2253a18c))
* **linter:** drop unchecked UTF-8 conversion in parse diagnostics ([#1356](https://github.com/ewhauser/shuck/issues/1356)) ([ee1e9b6](https://github.com/ewhauser/shuck/commit/ee1e9b658e18606f9d820ea69e61f0025acab8f9))
* **linter:** finish option-sensitive glob behavior migration ([#822](https://github.com/ewhauser/shuck/issues/822)) ([6900e1a](https://github.com/ewhauser/shuck/commit/6900e1ade4f90d31e916684b2630b2ca545518e6))
* **linter:** fuse smart-quote scan and trim capacity estimate ([#747](https://github.com/ewhauser/shuck/issues/747)) ([a334695](https://github.com/ewhauser/shuck/commit/a334695d256f696b3d50db408c68032e53ba2acc))
* **linter:** internalize directive parsing seam ([#756](https://github.com/ewhauser/shuck/issues/756)) ([e0168ce](https://github.com/ewhauser/shuck/commit/e0168ce3f0d0dd6d47bb6355ce1df09e1bacf231))
* **linter:** move array use classification into semantic ([#991](https://github.com/ewhauser/shuck/issues/991)) ([cf9537c](https://github.com/ewhauser/shuck/commit/cf9537c39e837233c062fdeef244959283070b64))
* **linter:** move C100 array policy into facts ([#819](https://github.com/ewhauser/shuck/issues/819)) ([276ebb5](https://github.com/ewhauser/shuck/commit/276ebb5a6dca66bf446834fa8b754afe6747b520))
* **linter:** register remaining ambient file contracts ([#966](https://github.com/ewhauser/shuck/issues/966)) ([1a77119](https://github.com/ewhauser/shuck/commit/1a771195866733ba968b7c32a5d9c6c2972490cb))
* **linter:** remove checker AST accessor ([#732](https://github.com/ewhauser/shuck/issues/732)) ([ae6050e](https://github.com/ewhauser/shuck/commit/ae6050e4100d1aaabda3950b28c30c0d8b9e56b6))
* **linter:** remove legacy fact accessors ([#1039](https://github.com/ewhauser/shuck/issues/1039)) ([212f1df](https://github.com/ewhauser/shuck/commit/212f1df7354d0c0dcd21c09459117505f1372114))
* **linter:** remove recursive traversal test harness ([#758](https://github.com/ewhauser/shuck/issues/758)) ([37287df](https://github.com/ewhauser/shuck/commit/37287df4a31d4b48cd9596b16fc67e021d6765d5))
* **linter:** remove stale dead code ([#738](https://github.com/ewhauser/shuck/issues/738)) ([4e5586b](https://github.com/ewhauser/shuck/commit/4e5586b51ea74c57c5f3f9f802f4b98233e67919))
* **linter:** remove substitution body walks ([#760](https://github.com/ewhauser/shuck/issues/760)) ([a16029b](https://github.com/ewhauser/shuck/commit/a16029bcd584539a8bffbc08c2e1c8ffe315408b))
* **linter:** remove suppression fallback walk ([#754](https://github.com/ewhauser/shuck/issues/754)) ([a787a72](https://github.com/ewhauser/shuck/commit/a787a72f07080dafefea03cf4467bf59526467e6))
* **linter:** replace public lint matrix ([#1008](https://github.com/ewhauser/shuck/issues/1008)) ([1126750](https://github.com/ewhauser/shuck/commit/112675050c1c10337f219bbc5e94279fca12ee72))
* **linter:** reuse command stream for conditional fact scans ([#759](https://github.com/ewhauser/shuck/issues/759)) ([92210da](https://github.com/ewhauser/shuck/commit/92210da2cde1f40fa65ebf7e9321af024d6d6b95))
* **linter:** reuse semantic command child index ([#727](https://github.com/ewhauser/shuck/issues/727)) ([b02fd74](https://github.com/ewhauser/shuck/commit/b02fd744e83348dd28fbf0b5c3bd3ae5ca1618df))
* **linter:** reuse semantic conditional traversal ([#761](https://github.com/ewhauser/shuck/issues/761)) ([28d6ca9](https://github.com/ewhauser/shuck/commit/28d6ca9f79bade240947b09f95bf069a2cc97f24))
* **linter:** reuse semantic visits for base prefix facts ([#762](https://github.com/ewhauser/shuck/issues/762)) ([7e5a8ef](https://github.com/ewhauser/shuck/commit/7e5a8efe456ab0366e035428b33304677717cc70))
* **linter:** reuse semantic visits for parse diagnostics ([#763](https://github.com/ewhauser/shuck/issues/763)) ([4e80dfa](https://github.com/ewhauser/shuck/commit/4e80dfaf4d8ea7887bdb5ff7a551e7d3d550fa8e))
* **linter:** reuse semantic walk for directive attachment ([#757](https://github.com/ewhauser/shuck/issues/757)) ([7eed58d](https://github.com/ewhauser/shuck/commit/7eed58dc9d53a3088d51925fb76a6d237e8047a6))
* **linter:** share fact-layer word subtree traversal ([#984](https://github.com/ewhauser/shuck/issues/984)) ([c12f513](https://github.com/ewhauser/shuck/commit/c12f5130c3cc499a604d682bcc67886fbdb3d32a))
* **linter:** share per-file shell resolution ([#1257](https://github.com/ewhauser/shuck/issues/1257)) ([7d533aa](https://github.com/ewhauser/shuck/commit/7d533aa0ab169cf691ca1f8983551234472100d5))
* **linter:** split ambient contracts module ([#902](https://github.com/ewhauser/shuck/issues/902)) ([d15aa7e](https://github.com/ewhauser/shuck/commit/d15aa7e361c101a4c697c977fbddddaca49672a8))
* **linter:** split linter fact stores ([#1034](https://github.com/ewhauser/shuck/issues/1034)) ([5f389a4](https://github.com/ewhauser/shuck/commit/5f389a4f4df99fe6e6f3be154433d4c625225d46))
* **parser:** make ZshOptionState Copy ([#865](https://github.com/ewhauser/shuck/issues/865)) ([dc5cfce](https://github.com/ewhauser/shuck/commit/dc5cfce9be487db4ef82e9fe90773333c5f3ca44))
* **parser:** split parser modules and tests ([#1043](https://github.com/ewhauser/shuck/issues/1043)) ([6479535](https://github.com/ewhauser/shuck/commit/64795353ba4f547b7ac49fec7a875e4f6b5d9c8d))
* **parser:** split word helpers into subdomains ([#1076](https://github.com/ewhauser/shuck/issues/1076)) ([9caae55](https://github.com/ewhauser/shuck/commit/9caae55430ddfd0f141f5f1d85665543b1fbd1a0))
* remove remaining dead code suppressions ([#739](https://github.com/ewhauser/shuck/issues/739)) ([26b7e01](https://github.com/ewhauser/shuck/commit/26b7e01db88dfe0b343b53610bc644b632d2ffd7))
* route source lookups through line indexes ([#986](https://github.com/ewhauser/shuck/issues/986)) ([bec4f3a](https://github.com/ewhauser/shuck/commit/bec4f3aae93dd7373751a6329229fedec768a831))
* **semantic:** add option-sensitive behavior query ([#818](https://github.com/ewhauser/shuck/issues/818)) ([91692a5](https://github.com/ewhauser/shuck/commit/91692a549d0243d0b99bfd667deea8545dd22c38))
* **semantic:** centralize transient scope boundaries ([#712](https://github.com/ewhauser/shuck/issues/712)) ([bdf5afd](https://github.com/ewhauser/shuck/commit/bdf5afdb2bcafe129a987f773b4e583175bb3772))
* **semantic:** expose nested function scope query ([#729](https://github.com/ewhauser/shuck/issues/729)) ([36517f6](https://github.com/ewhauser/shuck/commit/36517f674486d2859dd935c15e0aaed95270f9f1))
* **semantic:** extract call payload grouping ([#742](https://github.com/ewhauser/shuck/issues/742)) ([eae9632](https://github.com/ewhauser/shuck/commit/eae9632c9996cebf7bb3418b270d8f3c1acb2f5f))
* **semantic:** extract safe value flow queries ([#724](https://github.com/ewhauser/shuck/issues/724)) ([c3ec9fa](https://github.com/ewhauser/shuck/commit/c3ec9fa9533d703577aca8c65df35eec9707490d))
* **semantic:** index bindings by definition span ([#726](https://github.com/ewhauser/shuck/issues/726)) ([2624d2b](https://github.com/ewhauser/shuck/commit/2624d2b43831b5476026f1816131aa2c4bfb3849))
* **semantic:** index command contexts for linter facts ([#730](https://github.com/ewhauser/shuck/issues/730)) ([6932536](https://github.com/ewhauser/shuck/commit/6932536c0a6c7b0dabecb4a6fcb6f942e76321ae))
* **semantic:** move command containment queries out of linter ([#720](https://github.com/ewhauser/shuck/issues/720)) ([52d0a01](https://github.com/ewhauser/shuck/commit/52d0a012e5aa1111c274166f91e67d092da75309))
* **semantic:** move env-prefix reference queries into semantic ([#717](https://github.com/ewhauser/shuck/issues/717)) ([952c7e9](https://github.com/ewhauser/shuck/commit/952c7e9e3eefb4824b6504fff12e8831da4cc059))
* **semantic:** move reference summary queries out of linter ([#722](https://github.com/ewhauser/shuck/issues/722)) ([a8ec3b6](https://github.com/ewhauser/shuck/commit/a8ec3b67379f8e7fc708185976aa09bcdac3b47c))
* **semantic:** own case CLI reachability ([#743](https://github.com/ewhauser/shuck/issues/743)) ([aaabb15](https://github.com/ewhauser/shuck/commit/aaabb15044f76c2df5a8691ccc884ecaac98c123))
* **semantic:** reuse function scope index ([#741](https://github.com/ewhauser/shuck/issues/741)) ([6354af6](https://github.com/ewhauser/shuck/commit/6354af6d37ea42a984f417cd8b75e04bd67384c8))
* **semantic:** reuse lexical function lookup ([#740](https://github.com/ewhauser/shuck/issues/740)) ([a370b36](https://github.com/ewhauser/shuck/commit/a370b36a6501f420488946f84affffb92d7064d0))
* **semantic:** share resolved function call scope lookup ([#728](https://github.com/ewhauser/shuck/issues/728)) ([b297c42](https://github.com/ewhauser/shuck/commit/b297c4280559223e80b60631d1038ca8383be91a))
* **semantic:** split cfg module ([#907](https://github.com/ewhauser/shuck/issues/907)) ([9ed2444](https://github.com/ewhauser/shuck/commit/9ed2444573d35f4a6597a171440804090bb77438))
* **semantic:** split command topology module ([#904](https://github.com/ewhauser/shuck/issues/904)) ([96e7bbd](https://github.com/ewhauser/shuck/commit/96e7bbdea0e83897d94cc5de770b63ecf3e18621))
* **semantic:** split dataflow module ([#906](https://github.com/ewhauser/shuck/issues/906)) ([716867e](https://github.com/ewhauser/shuck/commit/716867eff46ac0b2cb9b8c538e5f64274bbb12f2))
* **server:** extract shared workspace function index ([#1228](https://github.com/ewhauser/shuck/issues/1228)) ([249bdda](https://github.com/ewhauser/shuck/commit/249bddaee492cfb5df051fa6d127dd5f063bddd4))

## [0.2.13](https://github.com/ewhauser/shuck/compare/v0.2.12...v0.2.13) (2026-12-15)


### Bug Fixes

* **check:** resolve sourced files across input directories and ShellCheck directive roots ([#1420](https://github.com/ewhauser/shuck/issues/1420)) ([c401924](https://github.com/ewhauser/shuck/commit/c4019242d6e02451246f3fbd6c0c7b9650857e24)), closes [#1407](https://github.com/ewhauser/shuck/issues/1407)
* **compat:** resolve source paths relative to the invocation directory ([#1421](https://github.com/ewhauser/shuck/issues/1421)) ([fb34261](https://github.com/ewhauser/shuck/commit/fb3426124f1bbfd73709238fd9eb135fda7906b1))
* keep quoted text intact in process substitutions and replacement patterns ([#1416](https://github.com/ewhauser/shuck/issues/1416)) ([5fbae80](https://github.com/ewhauser/shuck/commit/5fbae805b47ac4189618c2fa27a65f5c5c78567f))
* **parser:** parse `[` in regex bracket expressions and unmatched `{` words ([#1418](https://github.com/ewhauser/shuck/issues/1418)) ([84df98a](https://github.com/ewhauser/shuck/commit/84df98a975f49eee58d6c18400a385732d98f87b))
* **parser:** respect quotes in substitution patterns ([#1412](https://github.com/ewhauser/shuck/issues/1412)) ([76611df](https://github.com/ewhauser/shuck/commit/76611dfe38f875a2d1393cd244a36df278c12776))
* **server:** send fallback tracing to stderr ([#1404](https://github.com/ewhauser/shuck/issues/1404)) ([1c7e546](https://github.com/ewhauser/shuck/commit/1c7e5461781d118b98fbab5092f1ce1c75a3f697))

## [0.2.12](https://github.com/ewhauser/shuck/compare/v0.2.11...v0.2.12) (2026-11-29)


### Features

* **cli:** list clean files as passing tests in JUnit output ([#1398](https://github.com/ewhauser/shuck/issues/1398)) ([9b51f85](https://github.com/ewhauser/shuck/commit/9b51f859e7ee71000183757436b413ee4ecf2ec2)), closes [#1298](https://github.com/ewhauser/shuck/issues/1298)
* **nix:** add flake package and installation docs ([#1389](https://github.com/ewhauser/shuck/issues/1389)) ([71e6e9f](https://github.com/ewhauser/shuck/commit/71e6e9fcefab16f39ba73327a6d405f95344abc0))


### Bug Fixes

* **cli:** retain unreported parse failures in ShellCheck compatibility mode ([#1388](https://github.com/ewhauser/shuck/issues/1388)) ([b726f32](https://github.com/ewhauser/shuck/commit/b726f322591dad011a57870d3f9e44303016d68e))
* **formatter:** keep one-line case branches with switch-case-indent ([#1393](https://github.com/ewhauser/shuck/issues/1393)) ([a976d37](https://github.com/ewhauser/shuck/commit/a976d37cc3da971b2df29fe3d248a32af803ee1e)), closes [#1360](https://github.com/ewhauser/shuck/issues/1360)
* **linter:** report S043/SC2148 whenever the target shell is unknown ([#1395](https://github.com/ewhauser/shuck/issues/1395)) ([8f7199b](https://github.com/ewhauser/shuck/commit/8f7199bd26464f9e25454fb2cabcaa2b7d7f6b3e))
* **parser:** accept zsh short-form if, while, and until commands ([#1397](https://github.com/ewhauser/shuck/issues/1397)) ([9cb0c08](https://github.com/ewhauser/shuck/commit/9cb0c081a7983ddf42bbca35f9c7acc9065f6a2f))
* **semantic:** preinitialize Bash identity and clock variables ([#1385](https://github.com/ewhauser/shuck/issues/1385)) ([880d082](https://github.com/ewhauser/shuck/commit/880d082c486fccfafa414354decf522bb1f120df))
* **semantic:** recognize compsys parameters in zsh completion files ([#1396](https://github.com/ewhauser/shuck/issues/1396)) ([272a955](https://github.com/ewhauser/shuck/commit/272a955d51ca86bd4730438a42ef7bbe2edca1c6))

## [0.2.11](https://github.com/ewhauser/shuck/compare/v0.2.10...v0.2.11) (2026-11-17)


### Bug Fixes

* **deps:** update dependency next to v16.4.5 [security] ([#1382](https://github.com/ewhauser/shuck/issues/1382)) ([14d216e](https://github.com/ewhauser/shuck/commit/14d216e39e5fe6d643ca364418fe4003aee54889))
* **linter:** preserve escaped backslashes in ANSI-C quotes ([#1380](https://github.com/ewhauser/shuck/issues/1380)) ([6c40a4d](https://github.com/ewhauser/shuck/commit/6c40a4d508465d1d22d948e9dbbfbdd7664681cf))
* **parser:** preserve case patterns in process substitutions ([#1381](https://github.com/ewhauser/shuck/issues/1381)) ([76aaf2e](https://github.com/ewhauser/shuck/commit/76aaf2e5dd7cc063f171bc739992d86756b37275))
* **release:** verify dist installer with portable checksum commands ([#1379](https://github.com/ewhauser/shuck/issues/1379)) ([9af2bb6](https://github.com/ewhauser/shuck/commit/9af2bb6957c849362489d103a9d2c9ca2c7fdfe3))

## [0.2.10](https://github.com/ewhauser/shuck/compare/v0.2.9...v0.2.10) (2026-11-16)


### Bug Fixes

* **release:** use supported macOS runner for Apple Silicon ([#1376](https://github.com/ewhauser/shuck/issues/1376)) ([4eeda5f](https://github.com/ewhauser/shuck/commit/4eeda5fa0c687249a30b5cf41762b8901b758b90))

## [0.2.9](https://github.com/ewhauser/shuck/compare/v0.2.8...v0.2.9) (2026-11-09)


### Bug Fixes

* **parser:** isolate command substitution quotes in parameter operands ([#1361](https://github.com/ewhauser/shuck/issues/1361)) ([5312be6](https://github.com/ewhauser/shuck/commit/5312be6528432a3c395dae3c72ae2d71dd540e4b))

## [0.2.8](https://github.com/ewhauser/shuck/compare/v0.2.7...v0.2.8) (2026-11-01)


### Bug Fixes

* **deps:** update dependency next to v16.4.1 [security] ([#1349](https://github.com/ewhauser/shuck/issues/1349)) ([9e109b8](https://github.com/ewhauser/shuck/commit/9e109b87bd9f0c7b248d0f144e979e27f2732b24))
* **discover:** walk in a stable order when limits apply ([#1355](https://github.com/ewhauser/shuck/issues/1355)) ([b34f8e2](https://github.com/ewhauser/shuck/commit/b34f8e2fb0a4b17ecb2e7c0bda50083a93b42c2c))
* **linter:** classify jq named file arguments before filters ([#1350](https://github.com/ewhauser/shuck/issues/1350)) ([e223915](https://github.com/ewhauser/shuck/commit/e2239153eba41b5665d6086f3935f5d26ee0e7d3))
* **linter:** exempt every perl argument from C005 ([#1351](https://github.com/ewhauser/shuck/issues/1351)) ([01805cc](https://github.com/ewhauser/shuck/commit/01805cce104e76eb735be20aad217444737fb90c))
* **parser:** keep heredoc replay ordered when a body is read from replayed text ([#1354](https://github.com/ewhauser/shuck/issues/1354)) ([8510179](https://github.com/ewhauser/shuck/commit/8510179f188c82d339bf662e46a8284ee886d7b0)), closes [#1353](https://github.com/ewhauser/shuck/issues/1353)


### Refactor

* **linter:** drop unchecked UTF-8 conversion in parse diagnostics ([#1356](https://github.com/ewhauser/shuck/issues/1356)) ([ee1e9b6](https://github.com/ewhauser/shuck/commit/ee1e9b658e18606f9d820ea69e61f0025acab8f9))

## [0.2.7](https://github.com/ewhauser/shuck/compare/v0.2.6...v0.2.7) (2026-10-20)


### Bug Fixes

* **server:** honor lint.source-paths ([#1341](https://github.com/ewhauser/shuck/issues/1341)) ([4646189](https://github.com/ewhauser/shuck/commit/4646189b004b7d81746cc7aa3ffc491623208dc5))


### Documentation

* refresh AGENTS.md and README to match the workspace ([#1338](https://github.com/ewhauser/shuck/issues/1338)) ([f5e26ef](https://github.com/ewhauser/shuck/commit/f5e26ef80231d79f6a51bb9d9811b06fc016a614))


### Refactor

* **config:** share settings resolution across CLI, LSP, and WASM ([#1340](https://github.com/ewhauser/shuck/issues/1340)) ([f5449cf](https://github.com/ewhauser/shuck/commit/f5449cfbcfc17af7d17e48d1732ab14c667d3cd4))

## [0.2.6](https://github.com/ewhauser/shuck/compare/v0.2.5...v0.2.6) (2026-10-20)


### Bug Fixes

* **cli:** harden discovery, per-file I/O errors, write-back, and cache handling ([#1324](https://github.com/ewhauser/shuck/issues/1324)) ([8f0bb44](https://github.com/ewhauser/shuck/commit/8f0bb449bb84449bd0db6e2ad9f9176eb8b8d3c2))
* **extract:** map block scalar runs with leading blank lines and folded lines ([#1322](https://github.com/ewhauser/shuck/issues/1322)) ([2420ddc](https://github.com/ewhauser/shuck/commit/2420ddcd29df5e385f6b5d37c5380b3185d20857))
* **formatter:** derive range formatting edits from whole-file formatting ([#1323](https://github.com/ewhauser/shuck/issues/1323)) ([54eda56](https://github.com/ewhauser/shuck/commit/54eda566358b7b0e0d044a7e85ebaf5fcf9994bf))
* **formatter:** restore the shfmt benchmark oracle and fix content-changing output ([#1332](https://github.com/ewhauser/shuck/issues/1332)) ([abc6693](https://github.com/ewhauser/shuck/commit/abc66939548f2b8f0abce4aae22b23be40bce082))
* **formatter:** stop changing script behavior, harden deep inputs ([#1330](https://github.com/ewhauser/shuck/issues/1330)) ([54cdc49](https://github.com/ewhauser/shuck/commit/54cdc49c25e13399eb62389818586125f4e9ec77))
* **linter:** keep autofixes from breaking scripts ([#1328](https://github.com/ewhauser/shuck/issues/1328)) ([688c439](https://github.com/ewhauser/shuck/commit/688c439184257e6573ff28a1495de8e66ab8c599))
* **parser:** bound nesting, chain length, and reparse cost for adversarial input ([#1329](https://github.com/ewhauser/shuck/issues/1329)) ([24e84d9](https://github.com/ewhauser/shuck/commit/24e84d948a75aa131de39943d624ed7f3e7402e2))
* **parser:** keep N&gt;&WORD and N&lt;&WORD redirect targets intact as descriptor dups ([#1334](https://github.com/ewhauser/shuck/issues/1334)) ([be93088](https://github.com/ewhauser/shuck/commit/be9308893de342aae26da7f780a1245c4d11d29f))
* **parser:** recognize multi-digit file descriptor prefixes ([#1335](https://github.com/ewhauser/shuck/issues/1335)) ([bfadada](https://github.com/ewhauser/shuck/commit/bfadada0670d553c5669b481b8665aeb667e0bea))
* **run:** harden managed shell downloads and release workflows ([#1327](https://github.com/ewhauser/shuck/issues/1327)) ([157e4e0](https://github.com/ewhauser/shuck/commit/157e4e08414f1d77f7fcbe72835bdff275a3946f))
* **server:** harden LSP workspace indexing and stop per-keystroke full rebuilds ([#1326](https://github.com/ewhauser/shuck/issues/1326)) ([c3b14f8](https://github.com/ewhauser/shuck/commit/c3b14f8c448560a5d229c32ba0b32d4f0e106fd9))


### Performance

* **server:** stop re-linting per diagnostic line and harden LSP state handling ([#1325](https://github.com/ewhauser/shuck/issues/1325)) ([eeb1db7](https://github.com/ewhauser/shuck/commit/eeb1db71b9ff8196f1752667fbdf5ed2a74c1bd5))

## [0.2.5](https://github.com/ewhauser/shuck/compare/v0.2.4...v0.2.5) (2026-10-19)


### Features

* **formatter:** add range formatting support ([#1314](https://github.com/ewhauser/shuck/issues/1314)) ([e0ee308](https://github.com/ewhauser/shuck/commit/e0ee3085df0f89502c17c77ae8f0232b80b43242))


### Bug Fixes

* **linter:** guard recovered quote span past EOF ([#1316](https://github.com/ewhauser/shuck/issues/1316)) ([3c25904](https://github.com/ewhauser/shuck/commit/3c259040310e0ffe7fcd2c27566f9bfaa2eefda1))
* **linter:** preserve single-argument zsh slices ([#1319](https://github.com/ewhauser/shuck/issues/1319)) ([f0c1141](https://github.com/ewhauser/shuck/commit/f0c11413ad4a773b443359d220055c46d1f0f549))

## [0.2.4](https://github.com/ewhauser/shuck/compare/v0.2.3...v0.2.4) (2026-10-10)


### Bug Fixes

* **deps:** update dependency next to v16.3.6 [security] ([#1305](https://github.com/ewhauser/shuck/issues/1305)) ([904974e](https://github.com/ewhauser/shuck/commit/904974ecdfa1ca6655227fa240af8bf7a672fe7f))
* **deps:** update dependency next to v16.3.8 [security] ([#1311](https://github.com/ewhauser/shuck/issues/1311)) ([b2895e8](https://github.com/ewhauser/shuck/commit/b2895e8d8814ea77b409a5eca0686fe070e7b851))
* **linter:** validate smart quote source spans on recovered parses ([#1310](https://github.com/ewhauser/shuck/issues/1310)) ([c3793ab](https://github.com/ewhauser/shuck/commit/c3793ab879469092b6d360c06076eaf0cf1d9ce8))
* **semantic:** ignore zsh subscript flags in fallback references ([#1309](https://github.com/ewhauser/shuck/issues/1309)) ([4586505](https://github.com/ewhauser/shuck/commit/4586505a6a04841dd70599710e720ca81135ac0c))

## [0.2.3](https://github.com/ewhauser/shuck/compare/v0.2.2...v0.2.3) (2026-09-21)


### Features

* **semantic:** support ShellCheck source-path comments ([#1294](https://github.com/ewhauser/shuck/issues/1294)) ([5ae970a](https://github.com/ewhauser/shuck/commit/5ae970a55cf365eae32aed98c021a96cc70415f6))

## [0.2.2](https://github.com/ewhauser/shuck/compare/v0.2.1...v0.2.2) (2026-09-09)


### Bug Fixes

* **deps:** update dependency next to v16.3.3 [security] ([#1284](https://github.com/ewhauser/shuck/issues/1284)) ([30814cd](https://github.com/ewhauser/shuck/commit/30814cdcb189e7d4b238f0c36701fbb31a78de38))
* **server:** preserve local function definitions ([#1285](https://github.com/ewhauser/shuck/issues/1285)) ([33096c7](https://github.com/ewhauser/shuck/commit/33096c77f325c4d94667aabade70b38e83d22c9b))


### Performance

* **linter:** reduce repeated fact construction work ([#1279](https://github.com/ewhauser/shuck/issues/1279)) ([d39e459](https://github.com/ewhauser/shuck/commit/d39e45979bc8e3c49fbcb191b331d400c6867403))

## [0.2.1](https://github.com/ewhauser/shuck/compare/v0.2.0...v0.2.1) (2026-08-30)


### Bug Fixes

* **server:** resolve current-file source anchors ([#1273](https://github.com/ewhauser/shuck/issues/1273)) ([de286ae](https://github.com/ewhauser/shuck/commit/de286ae222f7abcc49adce695b3ce7330500f20f))

## [0.2.0](https://github.com/ewhauser/shuck/compare/v0.1.3...v0.2.0) (2026-08-29)


### ⚠ BREAKING CHANGES

* **api:** harden public analysis APIs ([#1268](https://github.com/ewhauser/shuck/issues/1268))

### Features

* **api:** harden public analysis APIs ([#1268](https://github.com/ewhauser/shuck/issues/1268)) ([e5f8733](https://github.com/ewhauser/shuck/commit/e5f87335f1c0058c89e4d6aa40658be6dfc4b879))
* **parser:** add GitHub Actions expression AST support ([#1270](https://github.com/ewhauser/shuck/issues/1270)) ([00fd650](https://github.com/ewhauser/shuck/commit/00fd650ab2a8e7a5f21cf06a99f42849b32b7ab7))


### Bug Fixes

* **api:** expose transitive rustdoc types ([#1269](https://github.com/ewhauser/shuck/issues/1269)) ([6cb2bad](https://github.com/ewhauser/shuck/commit/6cb2bad80ae2e5e0f14e52b6ea44f6777734d139))

## [0.1.3](https://github.com/ewhauser/shuck/compare/v0.1.2...v0.1.3) (2026-08-23)


### Features

* **server:** support cross-file variable navigation ([#1262](https://github.com/ewhauser/shuck/issues/1262)) ([722cfcd](https://github.com/ewhauser/shuck/commit/722cfcd7e09090de2e749abc512f47fa70a72b90))

## [0.1.2](https://github.com/ewhauser/shuck/compare/v0.1.1...v0.1.2) (2026-08-23)


### Features

* **formatter:** support per-file shell configuration ([#1258](https://github.com/ewhauser/shuck/issues/1258)) ([e89c7b8](https://github.com/ewhauser/shuck/commit/e89c7b82037e9a71eb71fdde0bca0d1dfdbe9275))


### Bug Fixes

* **formatter:** preserve multiline literal indentation ([#1260](https://github.com/ewhauser/shuck/issues/1260)) ([a06e9f7](https://github.com/ewhauser/shuck/commit/a06e9f7bce347cd66f432e4cae4cccc697b7894b))
* **formatter:** respect exclusions for stdin filenames ([#1256](https://github.com/ewhauser/shuck/issues/1256)) ([1783fb8](https://github.com/ewhauser/shuck/commit/1783fb86740ac9133bae42a18a74cad59758dad4))


### Documentation

* correct Homebrew install command ([#1255](https://github.com/ewhauser/shuck/issues/1255)) ([69d2d28](https://github.com/ewhauser/shuck/commit/69d2d289d1be7b9c6bbb3002ee41421779a6d1db))


### Refactor

* **linter:** share per-file shell resolution ([#1257](https://github.com/ewhauser/shuck/issues/1257)) ([7d533aa](https://github.com/ewhauser/shuck/commit/7d533aa0ab169cf691ca1f8983551234472100d5))

## [0.1.1](https://github.com/ewhauser/shuck/compare/v0.1.0...v0.1.1) (2026-08-03)


### Features

* **server:** enable cross-file rename by default ([#1243](https://github.com/ewhauser/shuck/issues/1243)) ([1d5cdc4](https://github.com/ewhauser/shuck/commit/1d5cdc4b2e263d36e1f46230e82fb769181bd2f8))
* **server:** enable workspace diagnostics by default ([#1242](https://github.com/ewhauser/shuck/issues/1242)) ([8814c4a](https://github.com/ewhauser/shuck/commit/8814c4a98f6e5a5819a55f142117e1cb190a373d))
* **server:** link resolvable source targets ([#1235](https://github.com/ewhauser/shuck/issues/1235)) ([c04d166](https://github.com/ewhauser/shuck/commit/c04d1662e5ed1a0e89343a4bfb90be872ffb299c))
* **server:** provide AST-based selection ranges ([#1240](https://github.com/ewhauser/shuck/issues/1240)) ([04a37e1](https://github.com/ewhauser/shuck/commit/04a37e156181c65aef6e9bd194148dc6209716b2))
* **server:** provide shell folding ranges ([#1239](https://github.com/ewhauser/shuck/issues/1239)) ([c017109](https://github.com/ewhauser/shuck/commit/c0171091d98550f0dfa8421bd39c73ae5fa18625))
* **server:** support bounded workspace diagnostics ([#1241](https://github.com/ewhauser/shuck/issues/1241)) ([1a4571b](https://github.com/ewhauser/shuck/commit/1a4571b354fb567765ba801f62174e0496563c35))

## [0.1.0](https://github.com/ewhauser/shuck/compare/v0.0.46...v0.1.0) (2026-08-02)


### ⚠ BREAKING CHANGES

* **ast:** store source positions as u32 ([#1230](https://github.com/ewhauser/shuck/issues/1230))

### Features

* **server:** complete sourced functions ([#1232](https://github.com/ewhauser/shuck/issues/1232)) ([3a15223](https://github.com/ewhauser/shuck/commit/3a15223573d70f7f1cb7a0f195b20610012610e9))
* **server:** find sourced function references ([#1234](https://github.com/ewhauser/shuck/issues/1234)) ([ad703a0](https://github.com/ewhauser/shuck/commit/ad703a07e87cefbc940e868469fb8a787a2a291d))
* **server:** hover sourced functions ([#1233](https://github.com/ewhauser/shuck/issues/1233)) ([bd477f7](https://github.com/ewhauser/shuck/commit/bd477f752b7248dcb2c93893a7d21f2186063f86))
* **server:** resolve sourced function definitions ([#1231](https://github.com/ewhauser/shuck/issues/1231)) ([22a547b](https://github.com/ewhauser/shuck/commit/22a547b63ae1a3a76a54aa9e545ed9775c7b25c4))


### Bug Fixes

* **server:** preserve call hierarchy definition identity ([#1221](https://github.com/ewhauser/shuck/issues/1221)) ([abed563](https://github.com/ewhauser/shuck/commit/abed563afe79a66d83112380c481747276d6e434))
* **server:** use position accessors in sourced hover ([#1237](https://github.com/ewhauser/shuck/issues/1237)) ([1909a4b](https://github.com/ewhauser/shuck/commit/1909a4bd4fca0867301c697f15199ed24fca9ef7))


### Performance

* **ast:** box fat AST enum payloads ([#1229](https://github.com/ewhauser/shuck/issues/1229)) ([2725413](https://github.com/ewhauser/shuck/commit/27254137cb9a2bc639846d743b9c6e77f73d3364))
* **ast:** inline the hot span-slice path ([#1224](https://github.com/ewhauser/shuck/issues/1224)) ([df4402e](https://github.com/ewhauser/shuck/commit/df4402ef47a61337821082ab30934d69c1b375c1))
* **ast:** store source positions as u32 ([#1230](https://github.com/ewhauser/shuck/issues/1230)) ([541db1b](https://github.com/ewhauser/shuck/commit/541db1b083cfd0202a57a8ce7b4836d14c4502e1))
* **linter:** collect fork-bomb self-pipes once ([#1225](https://github.com/ewhauser/shuck/issues/1225)) ([17c5f2e](https://github.com/ewhauser/shuck/commit/17c5f2e8ef5bd05ca7fc21e6445127e51037226d))
* **linter:** index C063 file-wide scans instead of repeating them ([#1219](https://github.com/ewhauser/shuck/issues/1219)) ([be4599a](https://github.com/ewhauser/shuck/commit/be4599a6fd832a945d514efaabbb7bef218745a0))
* **linter:** index statement spans for pipeline fact lookups ([#1226](https://github.com/ewhauser/shuck/issues/1226)) ([50df2f8](https://github.com/ewhauser/shuck/commit/50df2f8ef98ad89e9da8e15eb1225c55f33e33a5))
* **semantic:** answer scope_at from a flat segment table ([#1222](https://github.com/ewhauser/shuck/issues/1222)) ([497dd8b](https://github.com/ewhauser/shuck/commit/497dd8b3fa36f120fa8f27750efacf792552ee1d))
* **semantic:** slim the unused-assignment dataflow ([#1227](https://github.com/ewhauser/shuck/issues/1227)) ([82f68e6](https://github.com/ewhauser/shuck/commit/82f68e609c62973a52f9a476421e54804fe0285d))
* stop rebuilding substring searchers in hot scans ([#1220](https://github.com/ewhauser/shuck/issues/1220)) ([93bafc4](https://github.com/ewhauser/shuck/commit/93bafc46b0039e254fbb3fa6bc7ef8f4108676fb))


### Refactor

* **server:** extract shared workspace function index ([#1228](https://github.com/ewhauser/shuck/issues/1228)) ([249bdda](https://github.com/ewhauser/shuck/commit/249bddaee492cfb5df051fa6d127dd5f063bddd4))

## [0.0.46](https://github.com/ewhauser/shuck/compare/v0.0.45...v0.0.46) (2026-08-01)


### Features

* **formatter:** support config-based file exclusions ([#1196](https://github.com/ewhauser/shuck/issues/1196)) ([4d4307c](https://github.com/ewhauser/shuck/commit/4d4307cb908d4387dd98bcaf4b5857d60bb477bc))


### Bug Fixes

* **deps:** update dependency next to v16.2.11 [security] ([#1187](https://github.com/ewhauser/shuck/issues/1187)) ([c81e2a6](https://github.com/ewhauser/shuck/commit/c81e2a68c58fc8bdf20aebb9945737bafc3c5d69))
* **discover:** skip explicit plain YAML files ([#1199](https://github.com/ewhauser/shuck/issues/1199)) ([b6d4c00](https://github.com/ewhauser/shuck/commit/b6d4c00d61c565fcf2cb71fc7efacbe738b54598))
* **server:** resolve sourced calls in call hierarchy preparation ([#1198](https://github.com/ewhauser/shuck/issues/1198)) ([755a502](https://github.com/ewhauser/shuck/commit/755a502460d573767f6803b5df427d980eb4573f))


### Performance

* cut allocation churn across parse, semantic, and fact building ([#1201](https://github.com/ewhauser/shuck/issues/1201)) ([f82a331](https://github.com/ewhauser/shuck/commit/f82a331a7270ce182ae2a098cba717f36959e6fc))
* **linter:** eliminate quadratic completion-registration scans ([#1218](https://github.com/ewhauser/shuck/issues/1218)) ([2361882](https://github.com/ewhauser/shuck/commit/2361882453f19aa5ea46a10512c7cf5f036acd7b))
* **semantic:** speed up semantic model construction ([#1202](https://github.com/ewhauser/shuck/issues/1202)) ([2d94004](https://github.com/ewhauser/shuck/commit/2d940045ba42a8e02c5d4ad5713462c5a003c070))


### Documentation

* **server:** document LSP capability scope ([#1195](https://github.com/ewhauser/shuck/issues/1195)) ([116853c](https://github.com/ewhauser/shuck/commit/116853cc4df9d7a71ac4decab6b356d177bc207f))
* **server:** document sourced call hierarchy preparation ([#1200](https://github.com/ewhauser/shuck/issues/1200)) ([8058588](https://github.com/ewhauser/shuck/commit/805858866718668253ee286397d21d1ed46ca894))

## [0.0.45](https://github.com/ewhauser/shuck/compare/v0.0.44...v0.0.45) (2026-07-17)


### Features

* **linter:** implement remaining autofixes ([#1175](https://github.com/ewhauser/shuck/issues/1175)) ([7352f7d](https://github.com/ewhauser/shuck/commit/7352f7db61137df1e3af6e92dd04342886cf7622))


### Bug Fixes

* **discover:** analyze explicit shell inputs ([#1181](https://github.com/ewhauser/shuck/issues/1181)) ([09917ca](https://github.com/ewhauser/shuck/commit/09917ca93e4f56cfc2d3c6258685a815dbcebe1d))
* **formatter:** honor command substitution continuation style ([#1179](https://github.com/ewhauser/shuck/issues/1179)) ([0a9db31](https://github.com/ewhauser/shuck/commit/0a9db31a893417ffc39661b467991487b9becfe2))
* **parser:** preserve unterminated quote locations ([#1180](https://github.com/ewhauser/shuck/issues/1180)) ([8b9d310](https://github.com/ewhauser/shuck/commit/8b9d3103023d62a2d91c75d9d28cbf411e3858bd))


### Performance

* **linter:** index C063 cutoff candidates ([#1173](https://github.com/ewhauser/shuck/issues/1173)) ([b94d17a](https://github.com/ewhauser/shuck/commit/b94d17aa0b470f2431a17eaec599bbfff1f1946c))
* **linter:** pre-size word fact collections ([#1174](https://github.com/ewhauser/shuck/issues/1174)) ([7d346f5](https://github.com/ewhauser/shuck/commit/7d346f5099c6aa00782569898464e6cbe82db93f))

## [0.0.44](https://github.com/ewhauser/shuck/compare/v0.0.43...v0.0.44) (2026-07-15)


### Features

* **semantic,cli:** add # shuck: source= directive with opt-in target linting ([#1163](https://github.com/ewhauser/shuck/issues/1163)) ([776889f](https://github.com/ewhauser/shuck/commit/776889f5b1cfd341392c8788008385e2743311f6))
* **server:** add LSP call hierarchy for functions ([#1162](https://github.com/ewhauser/shuck/issues/1162)) ([921359b](https://github.com/ewhauser/shuck/commit/921359b37a181c14b2a4e2a882c726234d5c3dc7))
* **server:** cross-file call hierarchy over a workspace call-graph index ([#1147](https://github.com/ewhauser/shuck/issues/1147)) ([6c3cd84](https://github.com/ewhauser/shuck/commit/6c3cd8429920f438277a941fff6748c791c8da08))
* **wasm:** distribute Shuck through npm ([#1170](https://github.com/ewhauser/shuck/issues/1170)) ([748ce53](https://github.com/ewhauser/shuck/commit/748ce5326248e7e96d43b6e0af47e79304a8dfd4))


### Bug Fixes

* **ci:** make cargo audit installation reproducible ([#1166](https://github.com/ewhauser/shuck/issues/1166)) ([042fa10](https://github.com/ewhauser/shuck/commit/042fa104d50ee090f558ba781c83df58f12643d5))
* **formatter:** preserve heredocs in array substitutions ([#1167](https://github.com/ewhauser/shuck/issues/1167)) ([c24f73b](https://github.com/ewhauser/shuck/commit/c24f73bb0eb70a8e2dff125fc141e87361b0143b))


### Performance

* **linter:** fuse zsh array fanout analysis ([#1169](https://github.com/ewhauser/shuck/issues/1169)) ([d7a2d12](https://github.com/ewhauser/shuck/commit/d7a2d129a40fd84a5069c5aa04258081b4ca0edd))
* **semantic:** reuse recorded command info in flow analysis ([#1171](https://github.com/ewhauser/shuck/issues/1171)) ([f67de43](https://github.com/ewhauser/shuck/commit/f67de43fbd29d1c1e9f32ae1465359a5ef09c3f1))


### Documentation

* document GitHub Action ([#1168](https://github.com/ewhauser/shuck/issues/1168)) ([f79bf97](https://github.com/ewhauser/shuck/commit/f79bf97507839761997d094220fc2820003b1e8e))

## [0.0.43](https://github.com/ewhauser/shuck/compare/v0.0.42...v0.0.43) (2026-07-12)


### Features

* **cli:** support stdin in native check ([#1160](https://github.com/ewhauser/shuck/issues/1160)) ([d9c4a06](https://github.com/ewhauser/shuck/commit/d9c4a06a8434c555d20ccbcb4d1eed76c818eb73))


### Bug Fixes

* **linter:** explain terminating function calls ([#1156](https://github.com/ewhauser/shuck/issues/1156)) ([ce0091f](https://github.com/ewhauser/shuck/commit/ce0091facc79966f40ea18037953d318de2aa274))
* **parser:** bound simple command parsing with fuel ([#1159](https://github.com/ewhauser/shuck/issues/1159)) ([373977d](https://github.com/ewhauser/shuck/commit/373977d2949fc6270aa1b15f220193b77a22b1aa))
* **run:** accept shell registry schema v3 ([#1157](https://github.com/ewhauser/shuck/issues/1157)) ([2a91b4a](https://github.com/ewhauser/shuck/commit/2a91b4ae0115e69bb8bc3654d36d8981599af6da))
* **server:** exit cleanly when LSP client disconnects ([#1158](https://github.com/ewhauser/shuck/issues/1158)) ([11c7c52](https://github.com/ewhauser/shuck/commit/11c7c52f556f31a31f4d7091b00de96e7689845e))

## [0.0.42](https://github.com/ewhauser/shuck/compare/v0.0.41...v0.0.42) (2026-07-11)


### Features

* **config:** fall back to global ~/.config/shuck config ([#1143](https://github.com/ewhauser/shuck/issues/1143)) ([a7d659d](https://github.com/ewhauser/shuck/commit/a7d659d5e7e988f0e85f0317bfe9a31fff73aa1c))


### Bug Fixes

* **ast:** stop backtick recovery scan at first close ([#1081](https://github.com/ewhauser/shuck/issues/1081)) ([7a82d8c](https://github.com/ewhauser/shuck/commit/7a82d8c9174b67118b03175f677c041fc5e7955c))


### Performance

* **formatter:** build layout facts bottom-up ([#1086](https://github.com/ewhauser/shuck/issues/1086)) ([b60c6cc](https://github.com/ewhauser/shuck/commit/b60c6cc540d19e5500c7b0a87932927e339b67cb))
* **formatter:** cache compound close spans ([#1109](https://github.com/ewhauser/shuck/issues/1109)) ([8ad98f7](https://github.com/ewhauser/shuck/commit/8ad98f7da213e434ed91432be0f8ac7a45541ac6))
* **formatter:** reduce corpus allocations ([#1097](https://github.com/ewhauser/shuck/issues/1097)) ([d9421e7](https://github.com/ewhauser/shuck/commit/d9421e7d33c0938a940c704894462ec8c6da8c4b))
* **formatter:** reuse facts in render paths ([#1111](https://github.com/ewhauser/shuck/issues/1111)) ([4c4a5df](https://github.com/ewhauser/shuck/commit/4c4a5dfa0cb29c9bfddc395a308d7571ae31d73f))
* **linter:** cache S001 terminal-flow checks ([#1113](https://github.com/ewhauser/shuck/issues/1113)) ([1cf6571](https://github.com/ewhauser/shuck/commit/1cf6571e61170a7c0617384de6bfea0fb3f625e6))


### Refactor

* **formatter:** add layout plans ([#1101](https://github.com/ewhauser/shuck/issues/1101)) ([076dd71](https://github.com/ewhauser/shuck/commit/076dd71dedb8161fc5593455cc8ff01ed2117073))
* **formatter:** centralize raw shell syntax helpers ([#1085](https://github.com/ewhauser/shuck/issues/1085)) ([0313c66](https://github.com/ewhauser/shuck/commit/0313c66f64ab608325d7b8dbb17a9e03a5ba26de))
* **formatter:** centralize raw source inspection ([#1095](https://github.com/ewhauser/shuck/issues/1095)) ([ea843ac](https://github.com/ewhauser/shuck/commit/ea843ac411429d3d079d1bfe4811666d5485c488))
* **formatter:** consolidate comment planning ([#1102](https://github.com/ewhauser/shuck/issues/1102)) ([ba3308b](https://github.com/ewhauser/shuck/commit/ba3308baf68dc9094cd7a57a1b0f40f65b2890fd))
* **formatter:** deduplicate layout classification ([#1106](https://github.com/ewhauser/shuck/issues/1106)) ([687589d](https://github.com/ewhauser/shuck/commit/687589dec6b7b75a931977e5d87a0eef775786e0))
* **formatter:** finish compound body site bounds ([#1105](https://github.com/ewhauser/shuck/issues/1105)) ([ef501dd](https://github.com/ewhauser/shuck/commit/ef501ddb52b8aa3e46b42b0a501bf773334b00f9))
* **formatter:** reduce source scan cloning ([#1107](https://github.com/ewhauser/shuck/issues/1107)) ([a99e83e](https://github.com/ewhauser/shuck/commit/a99e83e7794278fbd51b792ee7d7be596b335e37))
* **formatter:** require render context facts ([#1089](https://github.com/ewhauser/shuck/issues/1089)) ([2c1f5e7](https://github.com/ewhauser/shuck/commit/2c1f5e7c987463e7dcddca097f5dee4dc76b7716))
* **formatter:** separate if layout selection ([#1087](https://github.com/ewhauser/shuck/issues/1087)) ([cf49f79](https://github.com/ewhauser/shuck/commit/cf49f79a450371d95dff5582030f2ab2e1063ddd))
* **formatter:** share compound body site logic ([#1096](https://github.com/ewhauser/shuck/issues/1096)) ([78d34b2](https://github.com/ewhauser/shuck/commit/78d34b2e332d864eadb8354f0a654e9a47c27eb1))
* **formatter:** share parse resolution flow ([#1092](https://github.com/ewhauser/shuck/issues/1092)) ([257a0bd](https://github.com/ewhauser/shuck/commit/257a0bdb547fc83bb959cf0739334d6898e3f12d))
* **formatter:** share raw shell block normalizer ([#1099](https://github.com/ewhauser/shuck/issues/1099)) ([d69d5f2](https://github.com/ewhauser/shuck/commit/d69d5f2ba0cbf419d0c1858cd4c8005b854dfde4))
* **formatter:** split command helpers by responsibility ([#1094](https://github.com/ewhauser/shuck/issues/1094)) ([5f7e3b5](https://github.com/ewhauser/shuck/commit/5f7e3b5cd2861876d925f78d674c594c2688d303))
* **formatter:** split formatter facts domains ([#1110](https://github.com/ewhauser/shuck/issues/1110)) ([14ac2da](https://github.com/ewhauser/shuck/commit/14ac2dacc2118fe56cd731bfe4a11789ce913467))
* **formatter:** split render plan layer ([#1112](https://github.com/ewhauser/shuck/issues/1112)) ([6cc2913](https://github.com/ewhauser/shuck/commit/6cc29137f016c1b9f1825c89f2e8290cac729473))
* **formatter:** split streaming helper modules ([#1091](https://github.com/ewhauser/shuck/issues/1091)) ([ac9bf6d](https://github.com/ewhauser/shuck/commit/ac9bf6d32dce07a1df0e200594a372f5346c9179))
* **formatter:** split visitor traversal modules ([#1082](https://github.com/ewhauser/shuck/issues/1082)) ([47aceef](https://github.com/ewhauser/shuck/commit/47aceeff70b0bbb9b26ffba3bdbed09d6b9c6518))
* **formatter:** split word formatter by domain ([#1084](https://github.com/ewhauser/shuck/issues/1084)) ([a1ac013](https://github.com/ewhauser/shuck/commit/a1ac013ba65de38b0f1c8c275d357ab74dd55670))
* **formatter:** split word render decisions ([#1108](https://github.com/ewhauser/shuck/issues/1108)) ([4b27e3b](https://github.com/ewhauser/shuck/commit/4b27e3bb88a3f0e587cb6e9ff1f0ea4ee5a3b192))
* **formatter:** table-drive fragment emission ([#1104](https://github.com/ewhauser/shuck/issues/1104)) ([50fc42b](https://github.com/ewhauser/shuck/commit/50fc42b97c8c999db37b30c37ead85bd63a88468))
* **formatter:** unify facts and layout pass ([#1100](https://github.com/ewhauser/shuck/issues/1100)) ([3a4263c](https://github.com/ewhauser/shuck/commit/3a4263c98aea9cc73feae9bb20a9c203639fe87a))
* **formatter:** unify formatter fact layout pass ([#1093](https://github.com/ewhauser/shuck/issues/1093)) ([492b6d2](https://github.com/ewhauser/shuck/commit/492b6d226ac40d8efcd9baa3e3f8aedc3602030d))
* **formatter:** use explicit render context ([#1090](https://github.com/ewhauser/shuck/issues/1090)) ([73faca3](https://github.com/ewhauser/shuck/commit/73faca36e78730445c17e0ba4ddb2a86acf61994))
* **formatter:** use structural close delimiters ([#1103](https://github.com/ewhauser/shuck/issues/1103)) ([89c685a](https://github.com/ewhauser/shuck/commit/89c685afc6ec404419895fc74c59682e8a6a8725))

## [0.0.41](https://github.com/ewhauser/shuck/compare/v0.0.40...v0.0.41) (2026-05-21)


### Features

* **formatter:** expose format command by default ([#1059](https://github.com/ewhauser/shuck/issues/1059)) ([33283da](https://github.com/ewhauser/shuck/commit/33283daf3ea27bb429e182964333a342a4103af6))
* **formatter:** restore shell formatter ([#1053](https://github.com/ewhauser/shuck/issues/1053)) ([e62dd71](https://github.com/ewhauser/shuck/commit/e62dd71424b9cd563fb2b91532e7e9642e76a12e))
* **linter:** add C016 stray control keyword rule ([#1042](https://github.com/ewhauser/shuck/issues/1042)) ([3a7949c](https://github.com/ewhauser/shuck/commit/3a7949cf83450fb932fc22270a1fc481d55d1640))
* **linter:** add C162 extra masked returns ([f66409a](https://github.com/ewhauser/shuck/commit/f66409afd98fe11e3f41a9c9873c17f348760abf))
* **linter:** add K006 rm rootish target rule ([e6a8b37](https://github.com/ewhauser/shuck/commit/e6a8b377f72eb115239c925baa353e79d2412426))
* **linter:** add K007 chmod sensitive path rule ([aa16519](https://github.com/ewhauser/shuck/commit/aa165195734cc29f7a2dedb23b6845adf672bb89))
* **linter:** add K008 fork bomb pattern rule ([c30c38f](https://github.com/ewhauser/shuck/commit/c30c38f78fd957cfeee225712edfa257482dd51b))
* **linter:** add S078 shebang shell policy rule ([0a89e43](https://github.com/ewhauser/shuck/commit/0a89e43106b4c507b19bd76593e4a3d421cc042a))
* **linter:** add S079 shebang form policy rule ([e648253](https://github.com/ewhauser/shuck/commit/e648253b97138451e16c0b3f8dbc6def89ef0efa))
* **linter:** add S080 script size threshold rule ([3f5e6d9](https://github.com/ewhauser/shuck/commit/3f5e6d9f7e5ade329dbe020fd4bb3ce9032aefcf))
* **linter:** add S081 file description rule ([f21518e](https://github.com/ewhauser/shuck/commit/f21518ec6c8364a56475b0f0c7b5ba1a448264ff))
* **linter:** add S082 todo format rule ([174fbd8](https://github.com/ewhauser/shuck/commit/174fbd8fb5df444561da25125b9d62f21709c65e))
* **linter:** add S083 missing function doc rule ([e72640d](https://github.com/ewhauser/shuck/commit/e72640d20b7f5a5eedba24f4a331206020c0f38f))
* **linter:** add S084 function doc content rule ([#1040](https://github.com/ewhauser/shuck/issues/1040)) ([68bec68](https://github.com/ewhauser/shuck/commit/68bec68e1848b606bff511f536d4359cec657190))
* **linter:** add S085 main entrypoint rule ([#1041](https://github.com/ewhauser/shuck/issues/1041)) ([a39cbb4](https://github.com/ewhauser/shuck/commit/a39cbb4548737ac42d5ec96fea3fe0f1bce22d1b))
* **linter:** fix c-style arithmetic diagnostics ([#1002](https://github.com/ewhauser/shuck/issues/1002)) ([d0d8f9f](https://github.com/ewhauser/shuck/commit/d0d8f9ffba2786b2e12ed16cda8d3845620c072f))
* **linter:** fix ssh local expansion diagnostics ([#1001](https://github.com/ewhauser/shuck/issues/1001)) ([8991782](https://github.com/ewhauser/shuck/commit/89917827c567299fc33b2fb655cef5eb26d8b7fc))
* **linter:** fix suspect closing quote diagnostics ([#1007](https://github.com/ewhauser/shuck/issues/1007)) ([eefbe2d](https://github.com/ewhauser/shuck/commit/eefbe2da7011e2e7e3140753604bea9847034f3c))
* **linter:** implement C016 stray closing keyword ([#1009](https://github.com/ewhauser/shuck/issues/1009)) ([e6dfe43](https://github.com/ewhauser/shuck/commit/e6dfe438ada3a1ce0deb3e766bd66aefb4bb72e9))
* **linter:** implement C023 leading zero arithmetic ([#1010](https://github.com/ewhauser/shuck/issues/1010)) ([75a44af](https://github.com/ewhauser/shuck/commit/75a44af96dcd44c32d8a9a0d12f3a75e0fcaa1d8))
* **linter:** implement C024 assignment spacing ([#1011](https://github.com/ewhauser/shuck/issues/1011)) ([0ca833d](https://github.com/ewhauser/shuck/commit/0ca833d7aa062818220b2c525b6d936c1f0289ac))
* **linter:** implement C027 bare done word ([#1012](https://github.com/ewhauser/shuck/issues/1012)) ([a394aa1](https://github.com/ewhauser/shuck/commit/a394aa19ce17973a9907bff7ebed27f73bfdef7d))
* **linter:** implement C031 bracket close spacing ([#1013](https://github.com/ewhauser/shuck/issues/1013)) ([9acbae6](https://github.com/ewhauser/shuck/commit/9acbae679bfe7abf018dcd90bfc81300c791f29b))
* **linter:** implement C032 jammed test bracket ([#1014](https://github.com/ewhauser/shuck/issues/1014)) ([dab0380](https://github.com/ewhauser/shuck/commit/dab0380d54d77217ac8b3942be7b7e2e5176304c))
* **linter:** implement C033 indented heredoc close ([98b68aa](https://github.com/ewhauser/shuck/commit/98b68aa1f5f9033710d42005f1f070f8ef176b52))
* **linter:** implement C034 unterminated if ([62f6c89](https://github.com/ewhauser/shuck/commit/62f6c89be566dde23c55bd753fdf35ff5c0a7e9f))
* **linter:** implement C044 bare glob command path ([8f2a5bb](https://github.com/ewhauser/shuck/commit/8f2a5bb4d08688d3982cec96f7d3ba801a03c921))
* **linter:** implement C045 diff marker line ([5c80793](https://github.com/ewhauser/shuck/commit/5c80793fa43a050b83ed1232a494ed1738f327c7))
* **linter:** implement C049 tautology chain ([#1019](https://github.com/ewhauser/shuck/issues/1019)) ([6b4e94f](https://github.com/ewhauser/shuck/commit/6b4e94fa50f5b186aac989132c9938de00cb6d35))
* **linter:** implement C051 duplicate redirect ([29883ee](https://github.com/ewhauser/shuck/commit/29883ee06af2e99fe62dfa1b281199a70281742d))
* **linter:** implement C052 assign special zero ([763e6a8](https://github.com/ewhauser/shuck/commit/763e6a802a9667f627edbc329c4d409dd612e4e0))
* **linter:** implement C053 spacey assign ([04e0f9e](https://github.com/ewhauser/shuck/commit/04e0f9ea289f745beeb7f07468ea4b1db5f1ccf7))
* **linter:** implement C158 implicit globals ([8a6ba6e](https://github.com/ewhauser/shuck/commit/8a6ba6eeced80b3c3f7d9efb80493799c0ef1214))
* **linter:** implement C159 mutable globals ([b0da635](https://github.com/ewhauser/shuck/commit/b0da63594dcb4e87f21781c8d56c68f422493e2a))
* **linter:** implement C160 unanchored source paths ([31d3df2](https://github.com/ewhauser/shuck/commit/31d3df26c81167c39cee8d4bfccc9f3f074b4f4b))
* **linter:** implement C161 function call ordering ([a46ae1f](https://github.com/ewhauser/shuck/commit/a46ae1fa730fb817a72c11fc3e30feb34e88a3b4))
* **linter:** implement rule-local autofixes ([#1000](https://github.com/ewhauser/shuck/issues/1000)) ([f63f18b](https://github.com/ewhauser/shuck/commit/f63f18b8a49206659f1de2c3cb4e404810736fd4))
* **server:** add document symbols ([#1045](https://github.com/ewhauser/shuck/issues/1045)) ([e05f65e](https://github.com/ewhauser/shuck/commit/e05f65ec6046c6c1d59a355cd926e8018b7d0980))
* **server:** add LSP editor features ([#1052](https://github.com/ewhauser/shuck/issues/1052)) ([923f249](https://github.com/ewhauser/shuck/commit/923f2493f05a73baab26cfd6429f161e791d6257))
* **server:** add semantic symbol hover ([#1050](https://github.com/ewhauser/shuck/issues/1050)) ([29be31f](https://github.com/ewhauser/shuck/commit/29be31f1c52337ca11796939847ae897b94371a3))
* **server:** add workspace symbols ([#1046](https://github.com/ewhauser/shuck/issues/1046)) ([bc82227](https://github.com/ewhauser/shuck/commit/bc822279e769059efe45719cb845367ce82fcb09))
* **server:** cache document analysis for LSP requests ([#1051](https://github.com/ewhauser/shuck/issues/1051)) ([ec1e1e7](https://github.com/ewhauser/shuck/commit/ec1e1e73d81d75ac6aaf3b380452db4e1a9245df))


### Bug Fixes

* **deps:** update dependency next to v16.2.6 [security] ([#996](https://github.com/ewhauser/shuck/issues/996)) ([9e15087](https://github.com/ewhauser/shuck/commit/9e150874a19658ea875fa0f20e64cd3aa1da6951))
* **formatter:** improve shfmt corpus conformance ([#1063](https://github.com/ewhauser/shuck/issues/1063)) ([0198a48](https://github.com/ewhauser/shuck/commit/0198a481d8bb944b748af93c43cb470a4b8e41c7))
* **formatter:** restore shfmt parity ([#1057](https://github.com/ewhauser/shuck/issues/1057)) ([f7ca339](https://github.com/ewhauser/shuck/commit/f7ca339ecd7c2a4da177d446577920065fc09294))
* **linter:** add documented autofixes ([#999](https://github.com/ewhauser/shuck/issues/999)) ([209d590](https://github.com/ewhauser/shuck/commit/209d590ce255c90cff5e7c340af2705d95490064))
* **linter:** handle missing xargs option arguments ([#995](https://github.com/ewhauser/shuck/issues/995)) ([98c1359](https://github.com/ewhauser/shuck/commit/98c135983eab87d40567f22edeac948bec7588b0))
* **linter:** keep unicode quote spans source-backed ([#998](https://github.com/ewhauser/shuck/issues/998)) ([e88f2f7](https://github.com/ewhauser/shuck/commit/e88f2f7130f964eb8a8be04e5525a1c5562a0ca4))
* **parser:** handle corpus shell edge cases ([#1062](https://github.com/ewhauser/shuck/issues/1062)) ([e0d948d](https://github.com/ewhauser/shuck/commit/e0d948d398ed20aff4168477d7a885750a424a18))
* **parser:** preserve command substitution spans ([#1064](https://github.com/ewhauser/shuck/issues/1064)) ([60e715a](https://github.com/ewhauser/shuck/commit/60e715a4447904851edd6e71e7e4e7c1c4320f1b))


### Performance

* **formatter:** parallelize file formatting ([#1065](https://github.com/ewhauser/shuck/issues/1065)) ([907aef7](https://github.com/ewhauser/shuck/commit/907aef73d685d703d7cca85ada46f6bc52765f09))
* **linter:** narrow zsh array fanout value-flow checks ([#990](https://github.com/ewhauser/shuck/issues/990)) ([c7f20bb](https://github.com/ewhauser/shuck/commit/c7f20bb442f1184f7b6fa9dd38729d61a88679ee))


### Reverts

* **linter:** roll back C162 extra masked returns ([#1054](https://github.com/ewhauser/shuck/issues/1054)) ([e25292a](https://github.com/ewhauser/shuck/commit/e25292a5c0cf4eb1c9416ee3fa669969fbdf4ff8))


### Documentation

* present shuck as lint, format, and server tool ([#1058](https://github.com/ewhauser/shuck/issues/1058)) ([cded150](https://github.com/ewhauser/shuck/commit/cded150d9a11760a43bfe9af5a190aa010b03465))
* specify LSP editor features ([#1044](https://github.com/ewhauser/shuck/issues/1044)) ([edad630](https://github.com/ewhauser/shuck/commit/edad6305605190067d47a438b55baafc87038680))
* tighten public API docs boundaries ([#1037](https://github.com/ewhauser/shuck/issues/1037)) ([9fe5fa2](https://github.com/ewhauser/shuck/commit/9fe5fa23a5ab131f06683ce144263ce803aeee8d))


### Refactor

* **ast:** share raw shell scanner ([#1080](https://github.com/ewhauser/shuck/issues/1080)) ([c2eab35](https://github.com/ewhauser/shuck/commit/c2eab35efeb5b3d8c13c34230ee1424815bde373))
* **formatter:** consolidate AST walking ([#1073](https://github.com/ewhauser/shuck/issues/1073)) ([9f400de](https://github.com/ewhauser/shuck/commit/9f400decbe1bdae837bd46ae21988a6008c46719))
* **formatter:** make render sinks type-safe ([#1077](https://github.com/ewhauser/shuck/issues/1077)) ([d72206b](https://github.com/ewhauser/shuck/commit/d72206b4d21f48a9f172d63a82dfd096c6c0fdee))
* **formatter:** move format cases out of lib ([#1071](https://github.com/ewhauser/shuck/issues/1071)) ([4e1354e](https://github.com/ewhauser/shuck/commit/4e1354e57574624694e5bc229ac63b7e619245fe))
* **formatter:** move layout facts into formatter facts ([#1075](https://github.com/ewhauser/shuck/issues/1075)) ([5644800](https://github.com/ewhauser/shuck/commit/5644800c1d42a3e3a8856306a1c0c10561924c57))
* **formatter:** move render classifications into facts ([#1079](https://github.com/ewhauser/shuck/issues/1079)) ([2e86ae3](https://github.com/ewhauser/shuck/commit/2e86ae3fa50c4e41832a59fbf8433cbf510bd763))
* **formatter:** remove generic format crate ([#1070](https://github.com/ewhauser/shuck/issues/1070)) ([464bc96](https://github.com/ewhauser/shuck/commit/464bc96bc39aa135492c86ca6784ea0d35979f9b))
* **formatter:** reuse indexer facts ([#1069](https://github.com/ewhauser/shuck/issues/1069)) ([6fc653f](https://github.com/ewhauser/shuck/commit/6fc653f18a7c78357b0dffc6381c3f04eacc503c))
* **formatter:** share raw shell scanner ([#1078](https://github.com/ewhauser/shuck/issues/1078)) ([3a062e2](https://github.com/ewhauser/shuck/commit/3a062e2f41b16b81219f3c76f668f3e7167ad9c1))
* **formatter:** simplify rewrites in one pass ([#1068](https://github.com/ewhauser/shuck/issues/1068)) ([217f52c](https://github.com/ewhauser/shuck/commit/217f52c8de5d5d81841fa9ea6f612b7ee1697e12))
* **formatter:** split stream formatter renderers ([#1072](https://github.com/ewhauser/shuck/issues/1072)) ([afb327f](https://github.com/ewhauser/shuck/commit/afb327f0776763129738ab4c899d8dc8170ac4a7))
* **formatter:** unify comment attachment model ([#1074](https://github.com/ewhauser/shuck/issues/1074)) ([99dbf42](https://github.com/ewhauser/shuck/commit/99dbf42f765b3656f6043f928cf9b856b41bb355))
* **linter:** move array use classification into semantic ([#991](https://github.com/ewhauser/shuck/issues/991)) ([cf9537c](https://github.com/ewhauser/shuck/commit/cf9537c39e837233c062fdeef244959283070b64))
* **linter:** remove legacy fact accessors ([#1039](https://github.com/ewhauser/shuck/issues/1039)) ([212f1df](https://github.com/ewhauser/shuck/commit/212f1df7354d0c0dcd21c09459117505f1372114))
* **linter:** replace public lint matrix ([#1008](https://github.com/ewhauser/shuck/issues/1008)) ([1126750](https://github.com/ewhauser/shuck/commit/112675050c1c10337f219bbc5e94279fca12ee72))
* **linter:** split linter fact stores ([#1034](https://github.com/ewhauser/shuck/issues/1034)) ([5f389a4](https://github.com/ewhauser/shuck/commit/5f389a4f4df99fe6e6f3be154433d4c625225d46))
* **parser:** split parser modules and tests ([#1043](https://github.com/ewhauser/shuck/issues/1043)) ([6479535](https://github.com/ewhauser/shuck/commit/64795353ba4f547b7ac49fec7a875e4f6b5d9c8d))
* **parser:** split word helpers into subdomains ([#1076](https://github.com/ewhauser/shuck/issues/1076)) ([9caae55](https://github.com/ewhauser/shuck/commit/9caae55430ddfd0f141f5f1d85665543b1fbd1a0))

## [0.0.40](https://github.com/ewhauser/shuck/compare/v0.0.39...v0.0.40) (2026-05-08)


### Features

* **docs:** add website contracts guide ([#965](https://github.com/ewhauser/shuck/issues/965)) ([f033b1f](https://github.com/ewhauser/shuck/commit/f033b1fd16cc0e7dd48585fa7681c09087a2cce8))
* **linter:** add declarative built-in contracts ([#968](https://github.com/ewhauser/shuck/issues/968)) ([ad464f2](https://github.com/ewhauser/shuck/commit/ad464f23c4dd3362c92c74e13375be63c161161a))
* **linter:** implement ambient contracts ([#964](https://github.com/ewhauser/shuck/issues/964)) ([4e16576](https://github.com/ewhauser/shuck/commit/4e16576a6e79d189a138373f887f9dc7c42af01e))
* **linter:** make ambient contracts declarative ([#969](https://github.com/ewhauser/shuck/issues/969)) ([3ddf40a](https://github.com/ewhauser/shuck/commit/3ddf40a1f45191afffe457d38ee6e7942d9564cd))


### Bug Fixes

* **linter:** add S042 autofix ([#982](https://github.com/ewhauser/shuck/issues/982)) ([709b56d](https://github.com/ewhauser/shuck/commit/709b56d372024062a015bc9c2543e0740b5cdf64))
* **linter:** add zsh framework contracts ([#970](https://github.com/ewhauser/shuck/issues/970)) ([bd78a60](https://github.com/ewhauser/shuck/commit/bd78a607df0d5d96f0b36c4d7e9cad1830a64438))
* **linter:** add zsh framework contracts for C006 ([#973](https://github.com/ewhauser/shuck/issues/973)) ([6845632](https://github.com/ewhauser/shuck/commit/684563246e3f4583faea2b45b143c828f2a9b560))
* **linter:** model powerlevel10k ambient contracts ([#967](https://github.com/ewhauser/shuck/issues/967)) ([e2cf65b](https://github.com/ewhauser/shuck/commit/e2cf65baaff6b6e45c1066a08f204618862ad4b6))
* **linter:** narrow C005 instructional output handling ([#972](https://github.com/ewhauser/shuck/issues/972)) ([916c04f](https://github.com/ewhauser/shuck/commit/916c04f47df502037f70f1a141c4eeee3ecc95cf))
* **linter:** tighten powerlevel10k runtime contracts ([#971](https://github.com/ewhauser/shuck/issues/971)) ([428cfeb](https://github.com/ewhauser/shuck/commit/428cfeb2fc5716a1dc2ded6877344254f9456f8c))


### Performance

* **indexer:** index expansion brace edges to drop two whole-source scans ([#983](https://github.com/ewhauser/shuck/issues/983)) ([89d72b0](https://github.com/ewhauser/shuck/commit/89d72b09ee6775f8c5a1bade00b54fde67253835))
* **linter:** cache enclosing function scope on CommandFact ([#979](https://github.com/ewhauser/shuck/issues/979)) ([4c47e7b](https://github.com/ewhauser/shuck/commit/4c47e7bba4705b8ef4a93edee7752b446d1a6f18))
* **linter:** drop dead escaped-template traversal scan ([#988](https://github.com/ewhauser/shuck/issues/988)) ([cedd9bb](https://github.com/ewhauser/shuck/commit/cedd9bb2f775ce75c09bedc59bd0a1f8d6dc601d))
* **linter:** fuse substitution-input walkers into one pass ([#976](https://github.com/ewhauser/shuck/issues/976)) ([d9372ee](https://github.com/ewhauser/shuck/commit/d9372ee0a90913750bc9e43a226dc438ee691848))
* **linter:** hoist substitution-occurrence collection into pass 1 ([#977](https://github.com/ewhauser/shuck/issues/977)) ([7959ed7](https://github.com/ewhauser/shuck/commit/7959ed7d752eb374a79579d13b30ede89a128f35))
* **linter:** index compound-assignment values by occurrence id ([#974](https://github.com/ewhauser/shuck/issues/974)) ([8a38dea](https://github.com/ewhauser/shuck/commit/8a38dea7df5a850d1e1804df802e90fb40d53e33))
* **linter:** index parameter operand word facts ([#987](https://github.com/ewhauser/shuck/issues/987)) ([0b2219f](https://github.com/ewhauser/shuck/commit/0b2219fedfc0742168f194d609cac2dcebe3cf0a))
* **linter:** reuse indexed backtick substitution spans ([#985](https://github.com/ewhauser/shuck/issues/985)) ([e5c4fe3](https://github.com/ewhauser/shuck/commit/e5c4fe35074e5344df2d08166914c0205fa61a6f))
* **linter:** skip array-like dataflow walk for uniform names ([#975](https://github.com/ewhauser/shuck/issues/975)) ([53e1118](https://github.com/ewhauser/shuck/commit/53e1118ee391561b4b4a7d85f04ee53b7d47b5af))
* **linter:** skip non-$ bytes in parameter expansion edge scan ([#980](https://github.com/ewhauser/shuck/issues/980)) ([65d7517](https://github.com/ewhauser/shuck/commit/65d75171bf145f6950b5288f69613940e23d48ed))
* **semantic:** skip unnecessary helper summary work ([#978](https://github.com/ewhauser/shuck/issues/978)) ([04b05a8](https://github.com/ewhauser/shuck/commit/04b05a86c303237f9b20025a88569ec0640885fd))


### Refactor

* **linter:** register remaining ambient file contracts ([#966](https://github.com/ewhauser/shuck/issues/966)) ([1a77119](https://github.com/ewhauser/shuck/commit/1a771195866733ba968b7c32a5d9c6c2972490cb))
* **linter:** share fact-layer word subtree traversal ([#984](https://github.com/ewhauser/shuck/issues/984)) ([c12f513](https://github.com/ewhauser/shuck/commit/c12f5130c3cc499a604d682bcc67886fbdb3d32a))
* route source lookups through line indexes ([#986](https://github.com/ewhauser/shuck/issues/986)) ([bec4f3a](https://github.com/ewhauser/shuck/commit/bec4f3aae93dd7373751a6329229fedec768a831))

## [0.0.39](https://github.com/ewhauser/shuck/compare/v0.0.38...v0.0.39) (2026-05-07)


### Features

* **semantic:** resolve zsh plugin dependencies ([#959](https://github.com/ewhauser/shuck/issues/959)) ([5f92ac1](https://github.com/ewhauser/shuck/commit/5f92ac1f75b59eeaf18421a14a8d9e336eb0fd32))


### Bug Fixes

* **linter:** handle zsh positional parameter subscripts ([#958](https://github.com/ewhauser/shuck/issues/958)) ([07456ca](https://github.com/ewhauser/shuck/commit/07456cab418d7cde494b0a6904e299bf2db8bcef))
* **semantic:** model unresolved zsh reply helper outputs ([#960](https://github.com/ewhauser/shuck/issues/960)) ([3b34dd7](https://github.com/ewhauser/shuck/commit/3b34dd752c4ef522bb0a914671bd1d931b222707))


### Documentation

* bump pre-commit rev pins to v0.0.38 ([#962](https://github.com/ewhauser/shuck/issues/962)) ([46bcfa0](https://github.com/ewhauser/shuck/commit/46bcfa0b44a241ee2931b9ab2a9ea652f0897b62))

## [0.0.38](https://github.com/ewhauser/shuck/compare/v0.0.37...v0.0.38) (2026-05-07)


### Features

* **semantic:** add zsh plugin manager adapters ([#955](https://github.com/ewhauser/shuck/issues/955)) ([d72c322](https://github.com/ewhauser/shuck/commit/d72c322d5c28b01509e86818833cdac33c5cd1fd))

## [0.0.37](https://github.com/ewhauser/shuck/compare/v0.0.36...v0.0.37) (2026-05-07)


### Bug Fixes

* **zsh:** preserve zinit associative array semantics ([#950](https://github.com/ewhauser/shuck/issues/950)) ([481f34e](https://github.com/ewhauser/shuck/commit/481f34ea79a0f9a9dc4413b2b9a436e3682510f0))

## [0.0.36](https://github.com/ewhauser/shuck/compare/v0.0.35...v0.0.36) (2026-05-07)


### Features

* add PyPI-backed pre-commit support ([#949](https://github.com/ewhauser/shuck/issues/949)) ([f1b277b](https://github.com/ewhauser/shuck/commit/f1b277b23c5855b92345347cb28c79d2343bba57))
* **zsh:** add plugin resolution support ([#944](https://github.com/ewhauser/shuck/issues/944)) ([e4c8560](https://github.com/ewhauser/shuck/commit/e4c85607ef35c01294cc33faa97a256533fddccf))


### Bug Fixes

* **cli:** add top-level version flag ([#940](https://github.com/ewhauser/shuck/issues/940)) ([4c757cf](https://github.com/ewhauser/shuck/commit/4c757cfd0a5ac6928fa240cec44532a7a0e03c46))
* **linter:** avoid recovered command lookup panics ([#941](https://github.com/ewhauser/shuck/issues/941)) ([d473093](https://github.com/ewhauser/shuck/commit/d4730931d05386193d23508243a0f58fd3ad4217))
* **linter:** consume zsh WORDCHARS assignments ([#929](https://github.com/ewhauser/shuck/issues/929)) ([9ec3aa2](https://github.com/ewhauser/shuck/commit/9ec3aa2757102544813b9e8f8ff22031c13b9e13))
* **linter:** suppress zsh literal map key reads ([#916](https://github.com/ewhauser/shuck/issues/916)) ([2930bbb](https://github.com/ewhauser/shuck/commit/2930bbb3725baa534944483a613178fb11521422))
* **parser:** handle zsh length parameter operations ([#915](https://github.com/ewhauser/shuck/issues/915)) ([549b941](https://github.com/ewhauser/shuck/commit/549b94153bd884840f62a558421dd6a92a06ffbe))
* **run:** retry ETXTBSY during system version probes ([#947](https://github.com/ewhauser/shuck/issues/947)) ([bec5041](https://github.com/ewhauser/shuck/commit/bec5041b2b0d3f98c93423bcf17caa178857b999))
* **semantic:** model deferred zsh plugin reads ([#948](https://github.com/ewhauser/shuck/issues/948)) ([4ead005](https://github.com/ewhauser/shuck/commit/4ead005841bc59acb6952ca02ae21bbd6f5f09c4))
* **zsh:** model core runtime and completion outputs ([#942](https://github.com/ewhauser/shuck/issues/942)) ([011a513](https://github.com/ewhauser/shuck/commit/011a513863d493fba11bbba1c05ce651e0cd53d5))
* **zsh:** model more core runtime parameters ([#945](https://github.com/ewhauser/shuck/issues/945)) ([c6edabe](https://github.com/ewhauser/shuck/commit/c6edabe953e3c9974adf25669f505cdc19cf7f65))
* **zsh:** resolve plugin framework sources ([#946](https://github.com/ewhauser/shuck/issues/946)) ([e277cf0](https://github.com/ewhauser/shuck/commit/e277cf02d53c8c628decf71a17fe0076547de2e4))


### Documentation

* **specs:** add zsh plugin resolution design ([#943](https://github.com/ewhauser/shuck/issues/943)) ([2a43354](https://github.com/ewhauser/shuck/commit/2a43354efdd979155a9a2c334f43be5c98fd9aa0))

## [0.0.35](https://github.com/ewhauser/shuck/compare/v0.0.34...v0.0.35) (2026-05-06)


### Bug Fixes

* **linter:** model zsh by-name builtin effects ([#866](https://github.com/ewhauser/shuck/issues/866)) ([8698cfc](https://github.com/ewhauser/shuck/commit/8698cfcef6a9bc5f5192cdcfe03ee3e3d2c2fe86))
* **linter:** recognize zsh completion ambient variables ([#899](https://github.com/ewhauser/shuck/issues/899)) ([81534b2](https://github.com/ewhauser/shuck/commit/81534b28dda90e72b6f447e49c1ac8dec414ba57))
* narrow zsh array scalar diagnostics ([#889](https://github.com/ewhauser/shuck/issues/889)) ([4832ec4](https://github.com/ewhauser/shuck/commit/4832ec4cbbd54354fe606b2006e9acb4be7a3484))
* **semantic:** bound zsh runtime summary reuse ([#896](https://github.com/ewhauser/shuck/issues/896)) ([ba903c9](https://github.com/ewhauser/shuck/commit/ba903c9e931f06f05960a210acc034e40ba920f1))


### Performance

* **linter:** avoid quadratic zsh reset flow lookup ([#885](https://github.com/ewhauser/shuck/issues/885)) ([f63afaf](https://github.com/ewhauser/shuck/commit/f63afaf395f19f4af4458011f5889087ce90472e))
* **linter:** cache ambient contract signals ([#905](https://github.com/ewhauser/shuck/issues/905)) ([6e1a3d6](https://github.com/ewhauser/shuck/commit/6e1a3d6e1153f402369bd0134a78ff9d624d329f))
* **linter:** reduce nonpersistent assignment scans ([#909](https://github.com/ewhauser/shuck/issues/909)) ([e28daeb](https://github.com/ewhauser/shuck/commit/e28daeb303f4c51f4ebf101f70f70b3767c80879))
* **linter:** speed up zsh array fanout facts ([#910](https://github.com/ewhauser/shuck/issues/910)) ([6103f4b](https://github.com/ewhauser/shuck/commit/6103f4b36c41b6e0c7a73e6b8bee03cdcbebdb4f))
* micro-optimizations ([#873](https://github.com/ewhauser/shuck/issues/873)) ([d2bdeac](https://github.com/ewhauser/shuck/commit/d2bdeacf6fbcca71e625605ad8cd1a0a06929328))
* reduce zsh runtime and C063 overhead ([#901](https://github.com/ewhauser/shuck/issues/901)) ([f1e3e86](https://github.com/ewhauser/shuck/commit/f1e3e8606fda9d042db3c30e514baf8759f098fd))
* **semantic:** cache zsh runtime function summaries ([#891](https://github.com/ewhauser/shuck/issues/891)) ([5375c44](https://github.com/ewhauser/shuck/commit/5375c445833abf47c76173dfcb2ddc71fa9eab89))
* **semantic:** pre-size zsh option analysis caches ([#908](https://github.com/ewhauser/shuck/issues/908)) ([547be8f](https://github.com/ewhauser/shuck/commit/547be8f91df2161caef17950a0d91185192161b2))


### Documentation

* mention LSP editor integration ([#881](https://github.com/ewhauser/shuck/issues/881)) ([05e5aad](https://github.com/ewhauser/shuck/commit/05e5aad134c26967f2c32207ba1bcac7595869ff))


### Refactor

* **linter:** split ambient contracts module ([#902](https://github.com/ewhauser/shuck/issues/902)) ([d15aa7e](https://github.com/ewhauser/shuck/commit/d15aa7e361c101a4c697c977fbddddaca49672a8))
* **semantic:** split cfg module ([#907](https://github.com/ewhauser/shuck/issues/907)) ([9ed2444](https://github.com/ewhauser/shuck/commit/9ed2444573d35f4a6597a171440804090bb77438))
* **semantic:** split command topology module ([#904](https://github.com/ewhauser/shuck/issues/904)) ([96e7bbd](https://github.com/ewhauser/shuck/commit/96e7bbdea0e83897d94cc5de770b63ecf3e18621))
* **semantic:** split dataflow module ([#906](https://github.com/ewhauser/shuck/issues/906)) ([716867e](https://github.com/ewhauser/shuck/commit/716867eff46ac0b2cb9b8c538e5f64274bbb12f2))

## [0.0.34](https://github.com/ewhauser/shuck/compare/v0.0.33...v0.0.34) (2026-05-05)


### Features

* **parser:** support zsh brace_ccl expansions ([#834](https://github.com/ewhauser/shuck/issues/834)) ([96aa400](https://github.com/ewhauser/shuck/commit/96aa40001e2dec2a3be8361cff55dbb104870885))


### Bug Fixes

* **linter:** account for zsh array fanout in word facts ([#837](https://github.com/ewhauser/shuck/issues/837)) ([e14d30c](https://github.com/ewhauser/shuck/commit/e14d30c9308331705c343bb3d0a44a3adf541103))
* **linter:** account for zsh file expansion order ([#839](https://github.com/ewhauser/shuck/issues/839)) ([9361305](https://github.com/ewhauser/shuck/commit/936130556dbce3e1fca9066c46b1813d8e91ffca))
* **linter:** account for zsh glob_subst in loop facts ([#836](https://github.com/ewhauser/shuck/issues/836)) ([5689e88](https://github.com/ewhauser/shuck/commit/5689e889e8f5050c22ba17472ebf165a7498d79d))
* **linter:** allow zsh brace-expanded declaration assignments ([#861](https://github.com/ewhauser/shuck/issues/861)) ([dbd3770](https://github.com/ewhauser/shuck/commit/dbd377053c4f00472139e8aca8c2f51c0247b123))
* **linter:** centralize active glob behavior in facts ([#844](https://github.com/ewhauser/shuck/issues/844)) ([e971618](https://github.com/ewhauser/shuck/commit/e9716181e7475c175f48e6d9b2ae62c578973f4a))
* **linter:** handle zsh brace_ccl in facts ([#842](https://github.com/ewhauser/shuck/issues/842)) ([f42db98](https://github.com/ewhauser/shuck/commit/f42db985c17225a1cd8e648c4b9bfc3a9b1bcceb))
* **linter:** handle zsh option-map commas ([#864](https://github.com/ewhauser/shuck/issues/864)) ([3334e31](https://github.com/ewhauser/shuck/commit/3334e31f210f682f63dec97429ca11b0df7511d0))
* **linter:** honor zsh split state in split facts ([#835](https://github.com/ewhauser/shuck/issues/835)) ([54580f5](https://github.com/ewhauser/shuck/commit/54580f5b6d0a8a0578e8eb9fdef9ac0c6f86663d))
* **linter:** model zsh function arity entrypoints ([#860](https://github.com/ewhauser/shuck/issues/860)) ([a998398](https://github.com/ewhauser/shuck/commit/a9983980d44dc348ae2ca4f66ecca7fb635c4d27))
* **linter:** model zsh octal arithmetic literals ([#845](https://github.com/ewhauser/shuck/issues/845)) ([60c0d84](https://github.com/ewhauser/shuck/commit/60c0d8453439b1acc25a2a8788b0c388c303ae88))
* **linter:** partition indexed array facts by behavior ([#841](https://github.com/ewhauser/shuck/issues/841)) ([aa73d23](https://github.com/ewhauser/shuck/commit/aa73d23aad513e69fe440798d4bb30a811c98bcb))
* **linter:** respect zsh equals in assignment facts ([#838](https://github.com/ewhauser/shuck/issues/838)) ([fb1673e](https://github.com/ewhauser/shuck/commit/fb1673eb0cd9b868b8467084423c6238ee539dd4))
* **linter:** suppress zsh delayed expansion C005 ([#863](https://github.com/ewhauser/shuck/issues/863)) ([b75fd7b](https://github.com/ewhauser/shuck/commit/b75fd7bc80f53957631405feb13b124adfba65b7))
* **linter:** treat zsh config namespaces as consumed ([#862](https://github.com/ewhauser/shuck/issues/862)) ([f91429c](https://github.com/ewhauser/shuck/commit/f91429cd80ac0b1105f0c83f2a20632555adf816))
* **parser:** handle zsh numeric assignments ([#851](https://github.com/ewhauser/shuck/issues/851)) ([7c23270](https://github.com/ewhauser/shuck/commit/7c23270c4ace68d7bf57068b8b9023fc8dc0fa9e))
* **parser:** support upstream zsh function and glob forms ([#831](https://github.com/ewhauser/shuck/issues/831)) ([0be09e7](https://github.com/ewhauser/shuck/commit/0be09e710dacd43afabe42bdc5f8073d47451864))
* **semantic:** cache zsh function option summaries ([#840](https://github.com/ewhauser/shuck/issues/840)) ([cf6cb80](https://github.com/ewhauser/shuck/commit/cf6cb80653f8ae578a7dc79927e0708da5374792))
* **semantic:** handle zsh associative runtime keys ([#849](https://github.com/ewhauser/shuck/issues/849)) ([1394489](https://github.com/ewhauser/shuck/commit/13944898e0a96e71cbf4b140dcb33bc2d87167cc))
* **semantic:** handle zsh regex match state ([#853](https://github.com/ewhauser/shuck/issues/853)) ([cd484e4](https://github.com/ewhauser/shuck/commit/cd484e4196f563874efd1652dd2d82def8d71b09))
* **semantic:** ignore zsh existence probe reads ([#846](https://github.com/ewhauser/shuck/issues/846)) ([7ba3ce8](https://github.com/ewhauser/shuck/commit/7ba3ce87be53cc1fc2eb5f58a1b7db05870d9d63))
* **semantic:** model zparseopts targets ([#859](https://github.com/ewhauser/shuck/issues/859)) ([0be9c62](https://github.com/ewhauser/shuck/commit/0be9c622d49ca6cbfc434f50c8a9ce7068af09d0))
* **semantic:** model zsh always cleanup reachability ([#852](https://github.com/ewhauser/shuck/issues/852)) ([4c57526](https://github.com/ewhauser/shuck/commit/4c5752637744587b8a197d54726d887fdf0a9332))
* **semantic:** model zsh by-name helper operands ([#858](https://github.com/ewhauser/shuck/issues/858)) ([c5b896e](https://github.com/ewhauser/shuck/commit/c5b896e2ffbaf6d41d86ab3d8b855a18ef2ce2fa))
* **semantic:** model zsh pipeline tail scope ([#868](https://github.com/ewhauser/shuck/issues/868)) ([61cca0f](https://github.com/ewhauser/shuck/commit/61cca0f7050f0371373f45e18b80fedd074d23c6))
* **zsh:** honor explicit pattern expansion ([#867](https://github.com/ewhauser/shuck/issues/867)) ([c953f34](https://github.com/ewhauser/shuck/commit/c953f34546e4dc06d29e9103cf517450b589de98))
* **zsh:** recognize integer declarations ([#857](https://github.com/ewhauser/shuck/issues/857)) ([28957e6](https://github.com/ewhauser/shuck/commit/28957e685b5c33a9fd92a7e3d76ce30c35a54bf9))


### Performance

* **linter:** collapse parameter expansion classification into one walk ([#854](https://github.com/ewhauser/shuck/issues/854)) ([ff17a59](https://github.com/ewhauser/shuck/commit/ff17a593044ee72b8f20f71ef9f0ba8ca4d8d898))
* **linter:** hoist array-like name lookup out of word fact loop ([#847](https://github.com/ewhauser/shuck/issues/847)) ([4955e78](https://github.com/ewhauser/shuck/commit/4955e781ebc29e76983bd0b50a388aea3aade2ef))
* **linter:** reuse cached SemanticAnalysis in word fact array fanout ([#848](https://github.com/ewhauser/shuck/issues/848)) ([15b1932](https://github.com/ewhauser/shuck/commit/15b19323575b0e69b856769d2a9b96b2c2176a5e))
* **parser:** box fat WordPart variant payloads ([#869](https://github.com/ewhauser/shuck/issues/869)) ([c865d5a](https://github.com/ewhauser/shuck/commit/c865d5a19f68a81d793b989b369cd1a484e97a4e))
* **parser:** inline ZshOptionState::merge field assignments ([#856](https://github.com/ewhauser/shuck/issues/856)) ([de32d34](https://github.com/ewhauser/shuck/commit/de32d3424978687deed21a02781947c19e825ef8))


### Refactor

* **parser:** make ZshOptionState Copy ([#865](https://github.com/ewhauser/shuck/issues/865)) ([dc5cfce](https://github.com/ewhauser/shuck/commit/dc5cfce9be487db4ef82e9fe90773333c5f3ca44))

## [0.0.33](https://github.com/ewhauser/shuck/compare/v0.0.32...v0.0.33) (2026-05-04)


### Features

* **server:** bootstrap LSP scaffold ([#813](https://github.com/ewhauser/shuck/issues/813)) ([8a8dcac](https://github.com/ewhauser/shuck/commit/8a8dcac29d901fafa55cf9e81f843e8bd681db9b))
* **server:** finish the remaining LSP behavior ([#821](https://github.com/ewhauser/shuck/issues/821)) ([a875ff9](https://github.com/ewhauser/shuck/commit/a875ff992db641f754eb4c7955665899ed1ba41c))
* **server:** implement LSP diagnostics pipeline ([#815](https://github.com/ewhauser/shuck/issues/815)) ([5fa78b0](https://github.com/ewhauser/shuck/commit/5fa78b05e13aa92944d32785d48287ca47859be5))


### Bug Fixes

* **linter:** allow zsh plain array scalar reads ([#809](https://github.com/ewhauser/shuck/issues/809)) ([9fb5557](https://github.com/ewhauser/shuck/commit/9fb5557f635bda2ce251e5ec90350e24295cd71e))
* **linter:** isolate local array history by function ([#799](https://github.com/ewhauser/shuck/issues/799)) ([e4b8be1](https://github.com/ewhauser/shuck/commit/e4b8be184bb0ad4748aed37071b936f27ff7bb24))
* **linter:** stop zsh scalar locals inheriting array refs ([#803](https://github.com/ewhauser/shuck/issues/803)) ([13548e5](https://github.com/ewhauser/shuck/commit/13548e563310cfcdd628b86979db44dfc8a8237d))
* **linter:** suppress zsh option-map arithmetic keys ([#810](https://github.com/ewhauser/shuck/issues/810)) ([c4e739e](https://github.com/ewhauser/shuck/commit/c4e739e483a4d4e20acb7a09215963221121756c))
* **server:** cache resolved project settings ([#823](https://github.com/ewhauser/shuck/issues/823)) ([73ce2a4](https://github.com/ewhauser/shuck/commit/73ce2a47efa12032b6bbf62d4cd2ad231590614e))


### Documentation

* specify option-sensitive facts ([#817](https://github.com/ewhauser/shuck/issues/817)) ([d7617a3](https://github.com/ewhauser/shuck/commit/d7617a3234e69d58e89839ec26f8ec339df79dbf))
* **website:** add editor integration guide ([#824](https://github.com/ewhauser/shuck/issues/824)) ([658eec5](https://github.com/ewhauser/shuck/commit/658eec5ebb41e215d7bdfb3f7094993e50accc0f))


### Refactor

* **config:** extract shared shuck-config crate ([#814](https://github.com/ewhauser/shuck/issues/814)) ([cfa1e98](https://github.com/ewhauser/shuck/commit/cfa1e98ab98e8f279bf0d7905df6cf5d9c411b13))
* **linter:** add remaining option-sensitive facts ([#825](https://github.com/ewhauser/shuck/issues/825)) ([5a8f3b4](https://github.com/ewhauser/shuck/commit/5a8f3b4348c3d9c091ead773aa90c0bd3d62945c))
* **linter:** deny wildcard enum matches in rules ([#820](https://github.com/ewhauser/shuck/issues/820)) ([9dae7e2](https://github.com/ewhauser/shuck/commit/9dae7e20a6b39b46c43d9ba49546facb2253a18c))
* **linter:** finish option-sensitive glob behavior migration ([#822](https://github.com/ewhauser/shuck/issues/822)) ([6900e1a](https://github.com/ewhauser/shuck/commit/6900e1ade4f90d31e916684b2630b2ca545518e6))
* **linter:** move C100 array policy into facts ([#819](https://github.com/ewhauser/shuck/issues/819)) ([276ebb5](https://github.com/ewhauser/shuck/commit/276ebb5a6dca66bf446834fa8b754afe6747b520))
* **semantic:** add option-sensitive behavior query ([#818](https://github.com/ewhauser/shuck/issues/818)) ([91692a5](https://github.com/ewhauser/shuck/commit/91692a549d0243d0b99bfd667deea8545dd22c38))

## [0.0.32](https://github.com/ewhauser/shuck/compare/v0.0.31...v0.0.32) (2026-05-03)


### Features

* **website:** add real-world repo benchmarks ([#800](https://github.com/ewhauser/shuck/issues/800)) ([c344ed3](https://github.com/ewhauser/shuck/commit/c344ed3e828768dd90a7ce5822e05a2940397b81))


### Bug Fixes

* **parser:** parse unbraced zsh subscripts ([#796](https://github.com/ewhauser/shuck/issues/796)) ([653d2fa](https://github.com/ewhauser/shuck/commit/653d2faebf7042be9f304923e4c2ce200367cad1))
* **parser:** parse zsh $+name subscripts ([#798](https://github.com/ewhauser/shuck/issues/798)) ([fb00399](https://github.com/ewhauser/shuck/commit/fb0039930dc815db467ad4c21cd8889e667b9c6c))
* **semantic:** model zsh predefined runtime names ([#795](https://github.com/ewhauser/shuck/issues/795)) ([c54a327](https://github.com/ewhauser/shuck/commit/c54a3273dc44e4ce93bce2a90772f76d1ad7a292))


### Documentation

* **specs:** add 018 language server spec ([#797](https://github.com/ewhauser/shuck/issues/797)) ([af039f4](https://github.com/ewhauser/shuck/commit/af039f48ee8330c57abdfa66b9b83eb3ccfde421))

## [0.0.31](https://github.com/ewhauser/shuck/compare/v0.0.30...v0.0.31) (2026-05-02)


### Features

* **cli:** add google named rule selector ([#785](https://github.com/ewhauser/shuck/issues/785)) ([d6cb49f](https://github.com/ewhauser/shuck/commit/d6cb49f67cc0b6d28c1389f4d86fe32c0101811f))
* **run:** add gbash and bashkit runtimes ([#791](https://github.com/ewhauser/shuck/issues/791)) ([c64e81d](https://github.com/ewhauser/shuck/commit/c64e81d0cd0549a6a00f2d255ba5aec58b36b58c))
* **run:** add managed shell runtime commands ([#787](https://github.com/ewhauser/shuck/issues/787)) ([8b2731e](https://github.com/ewhauser/shuck/commit/8b2731e7f3589310d2f50bd059c5e111bc41ee55))
* **run:** support BusyBox on Linux ([#792](https://github.com/ewhauser/shuck/issues/792)) ([01beeae](https://github.com/ewhauser/shuck/commit/01beeae4c8060968edb8d6ef0a8d4c9e2ea20bfa))


### Bug Fixes

* **run:** support shell registry manifests ([#789](https://github.com/ewhauser/shuck/issues/789)) ([4a09e4f](https://github.com/ewhauser/shuck/commit/4a09e4ff82ba19907ae431754e3e57e6226f1878))


### Documentation

* **rules:** spec Google Shell Style rules and stub metadata ([#784](https://github.com/ewhauser/shuck/issues/784)) ([84556b4](https://github.com/ewhauser/shuck/commit/84556b498747876de6d5f1cb11dfa5aa7634bbcd))
* **website:** add shuck run guide ([#793](https://github.com/ewhauser/shuck/issues/793)) ([ede00a9](https://github.com/ewhauser/shuck/commit/ede00a958e848b6bb836cdc8213292e55abda350))

## [0.0.30](https://github.com/ewhauser/shuck/compare/v0.0.29...v0.0.30) (2026-05-02)


### Bug Fixes

* **cli:** align full-output diagnostic highlights ([#782](https://github.com/ewhauser/shuck/issues/782)) ([3bbad9e](https://github.com/ewhauser/shuck/commit/3bbad9ef674a10bfb3843e565f654fc02f23e45c))

## [0.0.29](https://github.com/ewhauser/shuck/compare/v0.0.28...v0.0.29) (2026-04-30)


### Performance

* **linter:** trim possible-variable-misspelling lookup hotspots ([#777](https://github.com/ewhauser/shuck/issues/777)) ([f7dd4b9](https://github.com/ewhauser/shuck/commit/f7dd4b9c20431278a4f08e36de0103cb2b0fc557))

## [0.0.28](https://github.com/ewhauser/shuck/compare/v0.0.27...v0.0.28) (2026-04-30)


### Performance

* **linter:** binary-search zsh option snapshots, skip ASCII smart-quote scan ([#774](https://github.com/ewhauser/shuck/issues/774)) ([333e829](https://github.com/ewhauser/shuck/commit/333e82922f070acc37676c91008e711d75610ed3))
* **linter:** cut three lint-time hotspots on large zsh files ([#771](https://github.com/ewhauser/shuck/issues/771)) ([d8c656c](https://github.com/ewhauser/shuck/commit/d8c656cdc4d425977a039d8319775a7f1169fc1b))
* **linter:** drop densify-then-compact pass in LinterFactsBuilder ([#753](https://github.com/ewhauser/shuck/issues/753)) ([3933742](https://github.com/ewhauser/shuck/commit/39337420bd2cf7220cfa26f41d4716a39a7ac288))
* **linter:** index assignment-value target spans for misspelling rule ([#769](https://github.com/ewhauser/shuck/issues/769)) ([8ba2b4a](https://github.com/ewhauser/shuck/commit/8ba2b4ac4d575c5f1b6d75fc79c0746305da43d1))
* **linter:** precompute pending-until depths for parse-diagnostic checks ([#772](https://github.com/ewhauser/shuck/issues/772)) ([03ce0c5](https://github.com/ewhauser/shuck/commit/03ce0c5786cedde4ab4c4195cb6f4c8984ba2921))
* **linter:** scan command-leading words at byte level ([#770](https://github.com/ewhauser/shuck/issues/770)) ([e0216e2](https://github.com/ewhauser/shuck/commit/e0216e25094478a1ffea09caa9454c1f17ee42ab))
* **linter:** stream parse-diagnostic shell-like words ([#768](https://github.com/ewhauser/shuck/issues/768)) ([51decde](https://github.com/ewhauser/shuck/commit/51decde79f9583b191e78902168204fb3abade25))
* **linter:** use line index for parse-diagnostic span lookups ([#765](https://github.com/ewhauser/shuck/issues/765)) ([98bb635](https://github.com/ewhauser/shuck/commit/98bb635bbaa784b7fc2dae4ba213ba8eb737e41c))
* **parser:** watermark append-only fields in ParserCheckpoint ([#755](https://github.com/ewhauser/shuck/issues/755)) ([d7736af](https://github.com/ewhauser/shuck/commit/d7736afcc439ed64ba868ceae6219d575f821905))


### Refactor

* **linter:** add semantic command topology ([#764](https://github.com/ewhauser/shuck/issues/764)) ([467e29d](https://github.com/ewhauser/shuck/commit/467e29d3dd0279b24ff9845465a3c583fbfd99a6))
* **linter:** consolidate fact topology helpers ([#766](https://github.com/ewhauser/shuck/issues/766)) ([7622a77](https://github.com/ewhauser/shuck/commit/7622a7708a29861b8fd9bba05bd7f11838c1f1d3))
* **linter:** consolidate offset-to-position lookups behind Locator ([#767](https://github.com/ewhauser/shuck/issues/767)) ([719de41](https://github.com/ewhauser/shuck/commit/719de41dc010c0cbfe500852502db8b91766c0bb))
* **linter:** internalize directive parsing seam ([#756](https://github.com/ewhauser/shuck/issues/756)) ([e0168ce](https://github.com/ewhauser/shuck/commit/e0168ce3f0d0dd6d47bb6355ce1df09e1bacf231))
* **linter:** remove recursive traversal test harness ([#758](https://github.com/ewhauser/shuck/issues/758)) ([37287df](https://github.com/ewhauser/shuck/commit/37287df4a31d4b48cd9596b16fc67e021d6765d5))
* **linter:** remove substitution body walks ([#760](https://github.com/ewhauser/shuck/issues/760)) ([a16029b](https://github.com/ewhauser/shuck/commit/a16029bcd584539a8bffbc08c2e1c8ffe315408b))
* **linter:** remove suppression fallback walk ([#754](https://github.com/ewhauser/shuck/issues/754)) ([a787a72](https://github.com/ewhauser/shuck/commit/a787a72f07080dafefea03cf4467bf59526467e6))
* **linter:** reuse command stream for conditional fact scans ([#759](https://github.com/ewhauser/shuck/issues/759)) ([92210da](https://github.com/ewhauser/shuck/commit/92210da2cde1f40fa65ebf7e9321af024d6d6b95))
* **linter:** reuse semantic conditional traversal ([#761](https://github.com/ewhauser/shuck/issues/761)) ([28d6ca9](https://github.com/ewhauser/shuck/commit/28d6ca9f79bade240947b09f95bf069a2cc97f24))
* **linter:** reuse semantic visits for base prefix facts ([#762](https://github.com/ewhauser/shuck/issues/762)) ([7e5a8ef](https://github.com/ewhauser/shuck/commit/7e5a8efe456ab0366e035428b33304677717cc70))
* **linter:** reuse semantic visits for parse diagnostics ([#763](https://github.com/ewhauser/shuck/issues/763)) ([4e80dfa](https://github.com/ewhauser/shuck/commit/4e80dfaf4d8ea7887bdb5ff7a551e7d3d550fa8e))
* **linter:** reuse semantic walk for directive attachment ([#757](https://github.com/ewhauser/shuck/issues/757)) ([7eed58d](https://github.com/ewhauser/shuck/commit/7eed58dc9d53a3088d51925fb76a6d237e8047a6))

## [0.0.27](https://github.com/ewhauser/shuck/compare/v0.0.26...v0.0.27) (2026-04-29)


### Performance

* **ast:** single-pass Position::advanced_by ([#750](https://github.com/ewhauser/shuck/issues/750)) ([d71e87d](https://github.com/ewhauser/shuck/commit/d71e87da075cd7f67c21aaa97b5cd5c22417332a))
* cut ~18% of linter allocations on large fixtures ([#745](https://github.com/ewhauser/shuck/issues/745)) ([2a8898b](https://github.com/ewhauser/shuck/commit/2a8898bce0e75e7a443effd860b7b35b40927de0))
* **linter:** cut facts allocation blocks with SmallVec and BitVec ([#751](https://github.com/ewhauser/shuck/issues/751)) ([a75ca4d](https://github.com/ewhauser/shuck/commit/a75ca4d8941e5252bfbef6705557377feb75934f))
* **linter:** reuse semantic visits for substitution candidates ([#737](https://github.com/ewhauser/shuck/issues/737)) ([c21ce95](https://github.com/ewhauser/shuck/commit/c21ce9528afc8a2a57e62a901652b91625f0ea99))
* **parser:** short-circuit pure-literal source-backed words ([#748](https://github.com/ewhauser/shuck/issues/748)) ([550e588](https://github.com/ewhauser/shuck/commit/550e58878eaa717a88c5f42edfe8a3c093a84b32))
* **parser:** skip zsh glob word probe on non-zsh Word tokens ([#749](https://github.com/ewhauser/shuck/issues/749)) ([c6080d3](https://github.com/ewhauser/shuck/commit/c6080d39cb3ba2c596d2361973a8d6531f104986))


### Documentation

* **semantic:** document shuck-semantic public API ([#744](https://github.com/ewhauser/shuck/issues/744)) ([a4cf093](https://github.com/ewhauser/shuck/commit/a4cf09351b9c24150b8dbe9c6f881e459c5d4d15))


### Refactor

* **linter:** fuse smart-quote scan and trim capacity estimate ([#747](https://github.com/ewhauser/shuck/issues/747)) ([a334695](https://github.com/ewhauser/shuck/commit/a334695d256f696b3d50db408c68032e53ba2acc))
* **linter:** remove stale dead code ([#738](https://github.com/ewhauser/shuck/issues/738)) ([4e5586b](https://github.com/ewhauser/shuck/commit/4e5586b51ea74c57c5f3f9f802f4b98233e67919))
* remove remaining dead code suppressions ([#739](https://github.com/ewhauser/shuck/issues/739)) ([26b7e01](https://github.com/ewhauser/shuck/commit/26b7e01db88dfe0b343b53610bc644b632d2ffd7))
* **semantic:** extract call payload grouping ([#742](https://github.com/ewhauser/shuck/issues/742)) ([eae9632](https://github.com/ewhauser/shuck/commit/eae9632c9996cebf7bb3418b270d8f3c1acb2f5f))
* **semantic:** own case CLI reachability ([#743](https://github.com/ewhauser/shuck/issues/743)) ([aaabb15](https://github.com/ewhauser/shuck/commit/aaabb15044f76c2df5a8691ccc884ecaac98c123))
* **semantic:** reuse function scope index ([#741](https://github.com/ewhauser/shuck/issues/741)) ([6354af6](https://github.com/ewhauser/shuck/commit/6354af6d37ea42a984f417cd8b75e04bd67384c8))
* **semantic:** reuse lexical function lookup ([#740](https://github.com/ewhauser/shuck/issues/740)) ([a370b36](https://github.com/ewhauser/shuck/commit/a370b36a6501f420488946f84affffb92d7064d0))

## [0.0.26](https://github.com/ewhauser/shuck/compare/v0.0.25...v0.0.26) (2026-04-28)


### Bug Fixes

* **linter:** reduce S001 reviewed divergences ([#674](https://github.com/ewhauser/shuck/issues/674)) ([b1e790e](https://github.com/ewhauser/shuck/commit/b1e790e83bc1f00e45158fcce2dd26f90d71ead8))
* **semantic:** exclude synthetic ids from public commands iteration ([#689](https://github.com/ewhauser/shuck/issues/689)) ([51a745c](https://github.com/ewhauser/shuck/commit/51a745c87193f503b94b8a1926f7e65ce5f613b3))
* **semantic:** resolve alias function flow ([#714](https://github.com/ewhauser/shuck/issues/714)) ([a868986](https://github.com/ewhauser/shuck/commit/a868986a70b2b3119de02d7c73780d4e7dc4de36))


### Performance

* **ast:** add ASCII fast path to Position::advanced_by ([#718](https://github.com/ewhauser/shuck/issues/718)) ([639c717](https://github.com/ewhauser/shuck/commit/639c7174c0a429eaa929d9b5f081b4b1ca6029ea))
* **linter:** binary-search commands contained in pipeline span ([#723](https://github.com/ewhauser/shuck/issues/723)) ([242b837](https://github.com/ewhauser/shuck/commit/242b837746fe7883c9f11600f286c56685651f96))
* **linter:** borrow list segment assignment target from source ([#721](https://github.com/ewhauser/shuck/issues/721)) ([9d1c424](https://github.com/ewhauser/shuck/commit/9d1c424f047a7907e098bd72752dfde914659e7c))
* **linter:** borrow pipeline segment names from source ([#719](https://github.com/ewhauser/shuck/issues/719)) ([d70e7f5](https://github.com/ewhauser/shuck/commit/d70e7f506bc672f3ece5d75a54dcb9c0d7d21617))
* **linter:** drop redundant command-fact source-order scan ([#702](https://github.com/ewhauser/shuck/issues/702)) ([c729eaa](https://github.com/ewhauser/shuck/commit/c729eaadcdf0a6bc3691eca87fe7edef57399944))
* **linter:** index suppression command spans once per file ([#686](https://github.com/ewhauser/shuck/issues/686)) ([cdcf89e](https://github.com/ewhauser/shuck/commit/cdcf89e6abebe7ce5eda144bd0dd9495587875b3))
* **linter:** reuse semantic body indexes for arithmetic scans ([#734](https://github.com/ewhauser/shuck/issues/734)) ([e1dcca2](https://github.com/ewhauser/shuck/commit/e1dcca26b6d2cb9420b0778bdb38db933ac71076))
* **linter:** reuse semantic command body indexes ([#733](https://github.com/ewhauser/shuck/issues/733)) ([1f74c9c](https://github.com/ewhauser/shuck/commit/1f74c9c537355de337333892e3f9d19c3a3a2ed5))
* **linter:** tighten array-assignment split scalar expansion scan ([#708](https://github.com/ewhauser/shuck/issues/708)) ([964db94](https://github.com/ewhauser/shuck/commit/964db94e394b6c54a32d57a128eb949e079636fb))
* **semantic:** avoid condition context rescans ([#731](https://github.com/ewhauser/shuck/issues/731)) ([388c9d5](https://github.com/ewhauser/shuck/commit/388c9d5bf902a93cade0dfb5c16bf97ba11a127c))
* **semantic:** cache function-definition bindings index ([#685](https://github.com/ewhauser/shuck/issues/685)) ([1b51fdf](https://github.com/ewhauser/shuck/commit/1b51fdf59547f68ba8012bb9f4aa1b3483fc3994))
* **semantic:** hoist escaped-template scan to per-word ([#716](https://github.com/ewhauser/shuck/issues/716)) ([495cae1](https://github.com/ewhauser/shuck/commit/495cae17375a5abbef27af7754d676125adb710b))
* **semantic:** index callees by enclosing function in call graph BFS ([#715](https://github.com/ewhauser/shuck/issues/715)) ([0c5c7e3](https://github.com/ewhauser/shuck/commit/0c5c7e3f9e1697544c14ecd5b35ce83d423c6904))
* **semantic:** use dense visited bitset for cfg reachability DFS ([#713](https://github.com/ewhauser/shuck/issues/713)) ([35b370e](https://github.com/ewhauser/shuck/commit/35b370e1a86ca5d617fbc32bee9b31e8fc6ae140))


### Documentation

* **indexer:** document public API contracts ([#707](https://github.com/ewhauser/shuck/issues/707)) ([605bba5](https://github.com/ewhauser/shuck/commit/605bba5911e460f24d6d193f081ab7e0b05733cb))
* **parser:** document public API surface ([#705](https://github.com/ewhauser/shuck/issues/705)) ([1a5ff2b](https://github.com/ewhauser/shuck/commit/1a5ff2b2c8ae8d19997625036ac15ade0e54d558))


### Refactor

* **linter:** consolidate command substitution word traversal ([#697](https://github.com/ewhauser/shuck/issues/697)) ([d0c4c74](https://github.com/ewhauser/shuck/commit/d0c4c745a720424790e601b78a86e86741d96702))
* **linter:** remove checker AST accessor ([#732](https://github.com/ewhauser/shuck/issues/732)) ([ae6050e](https://github.com/ewhauser/shuck/commit/ae6050e4100d1aaabda3950b28c30c0d8b9e56b6))
* **linter:** reuse command topology facts ([#701](https://github.com/ewhauser/shuck/issues/701)) ([8972c79](https://github.com/ewhauser/shuck/commit/8972c79c7ed3dfcc82645e7d5f5eab648203fd0e))
* **linter:** reuse semantic command child index ([#727](https://github.com/ewhauser/shuck/issues/727)) ([b02fd74](https://github.com/ewhauser/shuck/commit/b02fd744e83348dd28fbf0b5c3bd3ae5ca1618df))
* **linter:** reuse semantic function scope checks ([#698](https://github.com/ewhauser/shuck/issues/698)) ([3be31d9](https://github.com/ewhauser/shuck/commit/3be31d9be51e590a35113f0d7882bb0a1dbad430))
* **linter:** reuse semantic function scope lookup ([#709](https://github.com/ewhauser/shuck/issues/709)) ([53e8232](https://github.com/ewhauser/shuck/commit/53e8232723064d91f3f1e3047090601cfded2716))
* **linter:** reuse semantic function scope lookup ([#710](https://github.com/ewhauser/shuck/issues/710)) ([bd9439c](https://github.com/ewhauser/shuck/commit/bd9439c3e2580f2a349e6b785680c96035b821a4))
* **linter:** reuse semantic reference span lookup ([#690](https://github.com/ewhauser/shuck/issues/690)) ([14552b5](https://github.com/ewhauser/shuck/commit/14552b5f1eaf41ce07f5f9480674972595c4000c))
* **linter:** reuse semantic reference span lookups ([#695](https://github.com/ewhauser/shuck/issues/695)) ([ae11246](https://github.com/ewhauser/shuck/commit/ae11246f419453cbcddd87b6a63322c72de8a00c))
* **linter:** share binding visibility helpers ([#703](https://github.com/ewhauser/shuck/issues/703)) ([01242ce](https://github.com/ewhauser/shuck/commit/01242ce7603923df2433cb2e9ebffeb4f6f19a3b))
* **semantic:** centralize assoc binding lookup ([#691](https://github.com/ewhauser/shuck/issues/691)) ([12b1dbd](https://github.com/ewhauser/shuck/commit/12b1dbdeb514224d3da9559792f3c2b0fa162a21))
* **semantic:** centralize function call resolution ([#694](https://github.com/ewhauser/shuck/issues/694)) ([f7dda8d](https://github.com/ewhauser/shuck/commit/f7dda8d2cc96b441790659edb06ab8c44362eced))
* **semantic:** centralize scope predicates ([#700](https://github.com/ewhauser/shuck/issues/700)) ([84fd1ae](https://github.com/ewhauser/shuck/commit/84fd1ae6fa690a0b81ab6a7c0df1bc1895351ec3))
* **semantic:** centralize transient scope boundaries ([#712](https://github.com/ewhauser/shuck/issues/712)) ([bdf5afd](https://github.com/ewhauser/shuck/commit/bdf5afdb2bcafe129a987f773b4e583175bb3772))
* **semantic:** consolidate CFG reachability traversal ([#693](https://github.com/ewhauser/shuck/issues/693)) ([3e98f75](https://github.com/ewhauser/shuck/commit/3e98f759031888f106a60fa045230ac8a2a8003c))
* **semantic:** consolidate enclosing function scope lookup ([#711](https://github.com/ewhauser/shuck/issues/711)) ([e4b6160](https://github.com/ewhauser/shuck/commit/e4b616048d3799d773434b43930fedabcb7565ac))
* **semantic:** expose function binding lookup ([#692](https://github.com/ewhauser/shuck/issues/692)) ([295702b](https://github.com/ewhauser/shuck/commit/295702bd3d89a0549fd64a76533359c9e51cc697))
* **semantic:** expose nested function scope query ([#729](https://github.com/ewhauser/shuck/issues/729)) ([36517f6](https://github.com/ewhauser/shuck/commit/36517f674486d2859dd935c15e0aaed95270f9f1))
* **semantic:** expose visible candidate bindings ([#696](https://github.com/ewhauser/shuck/issues/696)) ([979cc52](https://github.com/ewhauser/shuck/commit/979cc523deddac31e0941e388e207553cb5da102))
* **semantic:** extract safe value flow queries ([#724](https://github.com/ewhauser/shuck/issues/724)) ([c3ec9fa](https://github.com/ewhauser/shuck/commit/c3ec9fa9533d703577aca8c65df35eec9707490d))
* **semantic:** index bindings by definition span ([#726](https://github.com/ewhauser/shuck/issues/726)) ([2624d2b](https://github.com/ewhauser/shuck/commit/2624d2b43831b5476026f1816131aa2c4bfb3849))
* **semantic:** index command contexts for linter facts ([#730](https://github.com/ewhauser/shuck/issues/730)) ([6932536](https://github.com/ewhauser/shuck/commit/6932536c0a6c7b0dabecb4a6fcb6f942e76321ae))
* **semantic:** move command containment queries out of linter ([#720](https://github.com/ewhauser/shuck/issues/720)) ([52d0a01](https://github.com/ewhauser/shuck/commit/52d0a012e5aa1111c274166f91e67d092da75309))
* **semantic:** move env-prefix reference queries into semantic ([#717](https://github.com/ewhauser/shuck/issues/717)) ([952c7e9](https://github.com/ewhauser/shuck/commit/952c7e9e3eefb4824b6504fff12e8831da4cc059))
* **semantic:** move reference summary queries out of linter ([#722](https://github.com/ewhauser/shuck/issues/722)) ([a8ec3b6](https://github.com/ewhauser/shuck/commit/a8ec3b67379f8e7fc708185976aa09bcdac3b47c))
* **semantic:** move safe-value flow queries ([#706](https://github.com/ewhauser/shuck/issues/706)) ([6750771](https://github.com/ewhauser/shuck/commit/6750771b6264abc13ff88fa0ab9457b2b6aadff2))
* **semantic:** own command topology ([#687](https://github.com/ewhauser/shuck/issues/687)) ([c53dfb2](https://github.com/ewhauser/shuck/commit/c53dfb2fe8e4c3f92f38de9f4fce99137cacb50e))
* **semantic:** own function call reachability ([#704](https://github.com/ewhauser/shuck/issues/704)) ([49b23a6](https://github.com/ewhauser/shuck/commit/49b23a63671095d4492ee21662f730ff6427b566))
* **semantic:** share resolved function call scope lookup ([#728](https://github.com/ewhauser/shuck/issues/728)) ([b297c42](https://github.com/ewhauser/shuck/commit/b297c4280559223e80b60631d1038ca8383be91a))

## [0.0.25](https://github.com/ewhauser/shuck/compare/v0.0.24...v0.0.25) (2026-04-27)


### Bug Fixes

* **linter:** add autofix for redundant echo spaces ([#680](https://github.com/ewhauser/shuck/issues/680)) ([2548cc7](https://github.com/ewhauser/shuck/commit/2548cc7d90ae2fa9dbc49771ed178e00991125af))
* **semantic:** share function call binding resolution ([#675](https://github.com/ewhauser/shuck/issues/675)) ([f157215](https://github.com/ewhauser/shuck/commit/f1572152a00536377d5cfc1315011a469e170b39))


### Performance

* **linter:** add simple-glob fast path for case-pattern matcher ([#663](https://github.com/ewhauser/shuck/issues/663)) ([8ea3736](https://github.com/ewhauser/shuck/commit/8ea373654e8dcf60bdbfbfa05b68775453f758f9))
* **linter:** bracket nested-scope walks by command index ([#643](https://github.com/ewhauser/shuck/issues/643)) ([6c73acd](https://github.com/ewhauser/shuck/commit/6c73acda63bac51bdf4bb5b924b57d65476f7ba4))
* **linter:** collapse safe_value into S001 ([#647](https://github.com/ewhauser/shuck/issues/647)) ([df6423b](https://github.com/ewhauser/shuck/commit/df6423b605f61f698f24a7aaf9d0c7e8d691a811))
* **linter:** index function call sites via semantic call graph ([#649](https://github.com/ewhauser/shuck/issues/649)) ([7276273](https://github.com/ewhauser/shuck/commit/7276273d9aa810b1b4ed66cc6de2d99ca0ac4310))
* **linter:** reuse command-offset order in presence facts ([#672](https://github.com/ewhauser/shuck/issues/672)) ([fbe6c7a](https://github.com/ewhauser/shuck/commit/fbe6c7aa109a146ad8ce81068b533cc80c3130f2))
* **linter:** reuse semantic analysis for facts ([#667](https://github.com/ewhauser/shuck/issues/667)) ([80354fb](https://github.com/ewhauser/shuck/commit/80354fb61118aeccd0139cda7d3a1a14fe168630))
* **linter:** reuse semantic reference span index ([#662](https://github.com/ewhauser/shuck/issues/662)) ([c988df0](https://github.com/ewhauser/shuck/commit/c988df02d6ea149a2cc113b5748ad9d5440f9901))
* **linter:** skip array-split scan without command substitutions ([#638](https://github.com/ewhauser/shuck/issues/638)) ([856b673](https://github.com/ewhauser/shuck/commit/856b6739a066ec7cb1608cfaf381c8e54957d63e))
* **linter:** speed up facts builder hotspots ([#659](https://github.com/ewhauser/shuck/issues/659)) ([df0d258](https://github.com/ewhauser/shuck/commit/df0d258d60f424a5e2147b1deb3e7f3e9f5f05af))
* **linter:** speed up local-cross-reference rule ([#650](https://github.com/ewhauser/shuck/issues/650)) ([6699e42](https://github.com/ewhauser/shuck/commit/6699e42ab3fc1f0c7fc23ee2cc59a8a0f2e9266a))
* **linter:** u128 bitset NFA for case-pattern matcher ([#666](https://github.com/ewhauser/shuck/issues/666)) ([3a263b3](https://github.com/ewhauser/shuck/commit/3a263b320e70af5d54395709ca60fc90cba90b46))
* **semantic:** cache binding-block index for reachability queries ([#657](https://github.com/ewhauser/shuck/issues/657)) ([ecee0f0](https://github.com/ewhauser/shuck/commit/ecee0f08fd08568f19fd85d825d0d8755484ea52))
* **semantic:** speed up exact unused assignments ([#642](https://github.com/ewhauser/shuck/issues/642)) ([4ce6854](https://github.com/ewhauser/shuck/commit/4ce6854fc4a9ac84392721093c71580a87f029ef))
* **semantic:** use line-start index in source_line ([#681](https://github.com/ewhauser/shuck/issues/681)) ([e74288c](https://github.com/ewhauser/shuck/commit/e74288cf376434d15a4acb2918ae06ddb5638420))


### Refactor

* **cli:** split check command modules ([#656](https://github.com/ewhauser/shuck/issues/656)) ([1c45d9b](https://github.com/ewhauser/shuck/commit/1c45d9b2db7268f4db1ee7423c8fdf88f0320a5c))
* **linter:** add profiler frames for fact building ([#636](https://github.com/ewhauser/shuck/issues/636)) ([16a7538](https://github.com/ewhauser/shuck/commit/16a7538f5934f2d21c49e50ec075f35d367b6390))
* **linter:** move safe-value flow helpers to semantic ([#644](https://github.com/ewhauser/shuck/issues/644)) ([82d4619](https://github.com/ewhauser/shuck/commit/82d46196a2f36bcc23493aecdb99a63816043c1e))
* **linter:** reuse semantic list and pipeline shapes ([#679](https://github.com/ewhauser/shuck/issues/679)) ([124ac18](https://github.com/ewhauser/shuck/commit/124ac18549f2f609da33905d267aef5616947d6e))
* **linter:** reuse semantic statement sequences ([#677](https://github.com/ewhauser/shuck/issues/677)) ([83f7e56](https://github.com/ewhauser/shuck/commit/83f7e56dea72ae5f9cb2d878a36e8ef523b7ddb6))
* **linter:** share overwritten function analysis ([#651](https://github.com/ewhauser/shuck/issues/651)) ([dbaf467](https://github.com/ewhauser/shuck/commit/dbaf4672ad2b33dff952989f85c7138060d5650b))
* **linter:** split command option facts ([#645](https://github.com/ewhauser/shuck/issues/645)) ([4032284](https://github.com/ewhauser/shuck/commit/40322849494dce1a7f1272f3c3fd4a0725c1c997))
* **linter:** split word facts module ([#640](https://github.com/ewhauser/shuck/issues/640)) ([ad8d476](https://github.com/ewhauser/shuck/commit/ad8d476eaae64440b6caf95540ca946dc1b56f28))
* **linter:** split word span facts ([#653](https://github.com/ewhauser/shuck/issues/653)) ([06cc626](https://github.com/ewhauser/shuck/commit/06cc626004b7164ed5059f462a549948c4ff72ba))
* **parser:** narrow public API surface ([#682](https://github.com/ewhauser/shuck/issues/682)) ([2676e5e](https://github.com/ewhauser/shuck/commit/2676e5e141fa3fb718dd5eaa08ae9813149f3c9e))
* **parser:** split parser module internals ([#654](https://github.com/ewhauser/shuck/issues/654)) ([6fd5fa1](https://github.com/ewhauser/shuck/commit/6fd5fa11f6d4dd262b2a15e4e2aec9985ca29aa9))
* **semantic:** expose function binding facts ([#660](https://github.com/ewhauser/shuck/issues/660)) ([ee9231c](https://github.com/ewhauser/shuck/commit/ee9231c922da395bceba730e045309b670240306))
* **semantic:** expose function reachability helpers ([#648](https://github.com/ewhauser/shuck/issues/648)) ([06fa5ae](https://github.com/ewhauser/shuck/commit/06fa5ae98d67b2dd1260507a59488de383256884))
* **semantic:** expose nonpersistent assignment analysis ([#665](https://github.com/ewhauser/shuck/issues/665)) ([63c4c2f](https://github.com/ewhauser/shuck/commit/63c4c2f7e6f9aa263dcafa9545c9ea80cb175257))
* **semantic:** index declarations by command span ([#670](https://github.com/ewhauser/shuck/issues/670)) ([9e108bb](https://github.com/ewhauser/shuck/commit/9e108bb8f32b5aeb1ed12b846a5c94d3a55d6937))
* **semantic:** reuse command normalization for zsh effects ([#678](https://github.com/ewhauser/shuck/issues/678)) ([1987f05](https://github.com/ewhauser/shuck/commit/1987f05a6afbf0eff380052dd03609169238e41d))
* **semantic:** reuse recorded function scopes ([#668](https://github.com/ewhauser/shuck/issues/668)) ([2e3cf91](https://github.com/ewhauser/shuck/commit/2e3cf918d9e76c0f6a11b3b3b9136fa27164517c))
* **semantic:** share ancestor scope traversal ([#676](https://github.com/ewhauser/shuck/issues/676)) ([f3dd66e](https://github.com/ewhauser/shuck/commit/f3dd66ef324eae320d281e403b24aabe634c198e))
* **semantic:** share call graph construction ([#658](https://github.com/ewhauser/shuck/issues/658)) ([466f19b](https://github.com/ewhauser/shuck/commit/466f19b6661f43a9b4577c49c07f6fb645edbcad))
* **semantic:** split semantic builder modules ([#652](https://github.com/ewhauser/shuck/issues/652)) ([2995219](https://github.com/ewhauser/shuck/commit/29952194faf446c9b38ce565e294ab52a56ab059))
* **semantic:** split semantic facade modules ([#646](https://github.com/ewhauser/shuck/issues/646)) ([3b7b7db](https://github.com/ewhauser/shuck/commit/3b7b7dbed55713bfb42290a71b5430e4437b4c24))

## [0.0.24](https://github.com/ewhauser/shuck/compare/v0.0.23...v0.0.24) (2026-04-26)


### Bug Fixes

* **extract:** handle GitHub Actions workflow anchors ([#609](https://github.com/ewhauser/shuck/issues/609)) ([81d3e99](https://github.com/ewhauser/shuck/commit/81d3e9933c9018f23dd7682598fb9f55607c9c48))
* **extract:** parse GitHub Actions YAML with saphyr ([#615](https://github.com/ewhauser/shuck/issues/615)) ([2029aa5](https://github.com/ewhauser/shuck/commit/2029aa537d2a926518735083890f4cb74768bdc9))
* **linter:** ratchet S001 quote exposure parity ([#616](https://github.com/ewhauser/shuck/issues/616)) ([02f0b02](https://github.com/ewhauser/shuck/commit/02f0b02e2940b91d525284b7049b62b611de7640))


### Performance

* **indexer:** fold continuation discovery into line scan ([#623](https://github.com/ewhauser/shuck/issues/623)) ([b607123](https://github.com/ewhauser/shuck/commit/b607123f02b86c0a4739bcc86d18aa769796037e))
* **linter:** cache command scope to elide per-iteration scope_at ([#625](https://github.com/ewhauser/shuck/issues/625)) ([e3c9152](https://github.com/ewhauser/shuck/commit/e3c9152192a5f9ecf0eb37c4c14c9409babaf39a))
* **linter:** index unset commands for safe values ([#633](https://github.com/ewhauser/shuck/issues/633)) ([0d532ee](https://github.com/ewhauser/shuck/commit/0d532eece6c3a4c77f2c9323698525608db1a37b))
* **linter:** specialize scope compat misspelling scan ([#631](https://github.com/ewhauser/shuck/issues/631)) ([4e71dba](https://github.com/ewhauser/shuck/commit/4e71dbac4bb4ecf8da6b54bc730368ea8d1bb24c))
* **linter:** speed up misspelling lookup ([#629](https://github.com/ewhauser/shuck/issues/629)) ([59d676d](https://github.com/ewhauser/shuck/commit/59d676db222ffffbe024771973eb917742d47136))


### Documentation

* **website:** show rule autofix status ([#627](https://github.com/ewhauser/shuck/issues/627)) ([7b36f95](https://github.com/ewhauser/shuck/commit/7b36f95dc97ba4fa9102b83e3972cd033a6df06c))


### Refactor

* **linter:** move status capture values into facts ([#630](https://github.com/ewhauser/shuck/issues/630)) ([1e9c0dc](https://github.com/ewhauser/shuck/commit/1e9c0dceaa9d383001d0b7b9fe770ea545b2f920))
* **linter:** remove file context plumbing ([#622](https://github.com/ewhauser/shuck/issues/622)) ([4a84cfb](https://github.com/ewhauser/shuck/commit/4a84cfbd17723c6b04fa3613403ac4ea1af77cb4))
* **linter:** remove helper library context ([#620](https://github.com/ewhauser/shuck/issues/620)) ([8d2700a](https://github.com/ewhauser/shuck/commit/8d2700a04f1d9613741e72e59b8b969c9e4cbbe8))
* **linter:** remove shellspec context ([#621](https://github.com/ewhauser/shuck/issues/621)) ([3edae43](https://github.com/ewhauser/shuck/commit/3edae43e35e570659a378fe1f3156dea65efbfd9))
* **linter:** remove test harness context ([#618](https://github.com/ewhauser/shuck/issues/618)) ([ed5d84f](https://github.com/ewhauser/shuck/commit/ed5d84f91948bd19d0ca42461536cf4e64f782f1))
* **linter:** remove unused file context tags ([#617](https://github.com/ewhauser/shuck/issues/617)) ([8e8c803](https://github.com/ewhauser/shuck/commit/8e8c803a1dfbee67959083d520871ad8e29a7491))
* **linter:** use AST for ambient completion contracts ([#624](https://github.com/ewhauser/shuck/issues/624)) ([832c61c](https://github.com/ewhauser/shuck/commit/832c61c02fbf972714e56e62fa43cee986746c28))
* **linter:** use AST operands in safe value ([#628](https://github.com/ewhauser/shuck/issues/628)) ([b4b8923](https://github.com/ewhauser/shuck/commit/b4b89234c5b5b9934a082ca000f2f896d44f3f40))
* **linter:** use semantic declaration operands ([#632](https://github.com/ewhauser/shuck/issues/632)) ([a7cf8ce](https://github.com/ewhauser/shuck/commit/a7cf8ce3623ebc4ceb5d1bfd889a1bc9c24f252f))
* **semantic:** collect file-entry contracts during traversal ([#626](https://github.com/ewhauser/shuck/issues/626)) ([462ee56](https://github.com/ewhauser/shuck/commit/462ee5614005c1d60b024bf2584457ebaa179267))

## [0.0.23](https://github.com/ewhauser/shuck/compare/v0.0.22...v0.0.23) (2026-04-26)


### Features

* **cli:** support per-file shell overrides ([#608](https://github.com/ewhauser/shuck/issues/608)) ([fbfe3e2](https://github.com/ewhauser/shuck/commit/fbfe3e2f91932b4927e26cd1ab04cdf444784e5c))


### Bug Fixes

* **linter:** align S001 indirect expansion parity ([#596](https://github.com/ewhauser/shuck/issues/596)) ([6341fc9](https://github.com/ewhauser/shuck/commit/6341fc952b7badbf400b99fcf6f8b732af221d92))
* **linter:** align S001 safe optional values ([#594](https://github.com/ewhauser/shuck/issues/594)) ([7575800](https://github.com/ewhauser/shuck/commit/75758001e4e811c09f3488e5b7fc4679ee4f1a07))
* **linter:** clear S001 initializer self-reference divergences ([#598](https://github.com/ewhauser/shuck/issues/598)) ([2f7b5d7](https://github.com/ewhauser/shuck/commit/2f7b5d75bfb54e1b81ed857b20ef78d451392892))
* **linter:** generalize C006 build-flag parity ([#580](https://github.com/ewhauser/shuck/issues/580)) ([ff1c1dc](https://github.com/ewhauser/shuck/commit/ff1c1dcbc08fa83a2209b47e7acbd3a0a1aa12c5))
* **linter:** generalize xargs inline replace parity ([#581](https://github.com/ewhauser/shuck/issues/581)) ([6ac42f2](https://github.com/ewhauser/shuck/commit/6ac42f2cd684cdbcb7bd14c3720c0d152b68eaa8))
* **linter:** move C005 exemptions into facts ([#583](https://github.com/ewhauser/shuck/issues/583)) ([77b6028](https://github.com/ewhauser/shuck/commit/77b60286dd347fbea9b1eb8143309b30098ad859))
* **linter:** share shell dialect parsing policy ([#600](https://github.com/ewhauser/shuck/issues/600)) ([925b6c4](https://github.com/ewhauser/shuck/commit/925b6c49fe8d844e983e4c749c6d88b6cf63cd78))
* **linter:** stop ambient contracts initializing runtime names ([#582](https://github.com/ewhauser/shuck/issues/582)) ([4ec1349](https://github.com/ewhauser/shuck/commit/4ec1349260d0f4020c512e978973562de4eeb6cd))
* **website:** keep rule docs in sync ([#607](https://github.com/ewhauser/shuck/issues/607)) ([c687090](https://github.com/ewhauser/shuck/commit/c687090269637e1a1cffb1bfe63951af7e20aaaf))


### Performance

* **linter:** avoid sorting command fact relationships ([#590](https://github.com/ewhauser/shuck/issues/590)) ([789d785](https://github.com/ewhauser/shuck/commit/789d785b9269ca9fa00c256a4fb34551ad9a808f))
* **linter:** cache C133 builtin array history ([#602](https://github.com/ewhauser/shuck/issues/602)) ([697b6b1](https://github.com/ewhauser/shuck/commit/697b6b16b4f330182b443f4af29d6111d59515ab))
* **linter:** index C063 activation windows ([#597](https://github.com/ewhauser/shuck/issues/597)) ([8954525](https://github.com/ewhauser/shuck/commit/8954525d7ba5adfa9b38e3196749c8a95a9fb346))
* **linter:** index possible misspelling candidates ([#603](https://github.com/ewhauser/shuck/issues/603)) ([1e6ba31](https://github.com/ewhauser/shuck/commit/1e6ba31f9f3c64e887b13c307ac714cbddb3df86))
* **linter:** reduce facts allocation churn ([#584](https://github.com/ewhauser/shuck/issues/584)) ([b7cbee1](https://github.com/ewhauser/shuck/commit/b7cbee11bffb65044638618d712b50717794e468))
* **linter:** reduce facts-layer allocation churn ([#578](https://github.com/ewhauser/shuck/issues/578)) ([f0a282f](https://github.com/ewhauser/shuck/commit/f0a282fc9d6c47c1a3fcc5e3dc8ed745f1e3e322))
* **linter:** reuse command relationships in facts ([#592](https://github.com/ewhauser/shuck/issues/592)) ([585bbe9](https://github.com/ewhauser/shuck/commit/585bbe964170f5c780113c6482cb6d26dbde2b92))
* **linter:** reuse command relationships in more facts ([#593](https://github.com/ewhauser/shuck/issues/593)) ([e0b8708](https://github.com/ewhauser/shuck/commit/e0b8708728e13ef7f52922a529b08c7029ee38ed))
* **semantic:** avoid eager reaching map materialization ([#591](https://github.com/ewhauser/shuck/issues/591)) ([22fe078](https://github.com/ewhauser/shuck/commit/22fe078d8552d159df8c966f04fae969107f3fc6))
* **semantic:** index parameter guard flow refs ([#605](https://github.com/ewhauser/shuck/issues/605)) ([d6bb74d](https://github.com/ewhauser/shuck/commit/d6bb74d2d3523b939ab8a1002d230ec264183799))
* **semantic:** reduce CFG allocation churn ([#587](https://github.com/ewhauser/shuck/issues/587)) ([1e66db0](https://github.com/ewhauser/shuck/commit/1e66db092dd7ea456746aca451a526037cfd05f7))
* speed up large corpus hotspot analysis ([#585](https://github.com/ewhauser/shuck/issues/585)) ([1fc11ae](https://github.com/ewhauser/shuck/commit/1fc11aefbae0147bb818cc85ff03bf0ce9d155a4))


### Documentation

* add AST arena migration spec ([#586](https://github.com/ewhauser/shuck/issues/586)) ([07567bb](https://github.com/ewhauser/shuck/commit/07567bb7d66e9cf18ac73af1adb184cefc9f93eb))
* add suppression guide ([#611](https://github.com/ewhauser/shuck/issues/611)) ([239f4c8](https://github.com/ewhauser/shuck/commit/239f4c87ff7b2736e9ace162e033279d7c9f0f5d))
* **website:** generate settings reference ([#610](https://github.com/ewhauser/shuck/issues/610)) ([fc381df](https://github.com/ewhauser/shuck/commit/fc381df6a2c872752cb5d0e1ca9b6b3273a46003))


### Refactor

* **formatter:** replace formatter implementation with stubs ([#588](https://github.com/ewhauser/shuck/issues/588)) ([800d9f3](https://github.com/ewhauser/shuck/commit/800d9f3a089a0e8f19a3741abf866ff5e6998c08))

## [0.0.22](https://github.com/ewhauser/shuck/compare/v0.0.21...v0.0.22) (2026-04-25)


### Bug Fixes

* **cache:** tighten file cache invalidation ([#548](https://github.com/ewhauser/shuck/issues/548)) ([ea222d7](https://github.com/ewhauser/shuck/commit/ea222d7ce37c20f2db24167afd6968a8dcdeb7d4))
* **cli:** preserve parse failure exit status ([#549](https://github.com/ewhauser/shuck/issues/549)) ([6281202](https://github.com/ewhauser/shuck/commit/628120254cae74f4eca3f57b71dec47be1c31ff8))
* **linter:** align C001 conformance ([#556](https://github.com/ewhauser/shuck/issues/556)) ([92a1d98](https://github.com/ewhauser/shuck/commit/92a1d9861951eee0494cdf57a72c79d4a67ece55))
* **linter:** align C057 with SC2328 ([#567](https://github.com/ewhauser/shuck/issues/567)) ([6034796](https://github.com/ewhauser/shuck/commit/6034796858dab26d1fefe5dd8af54c686189dd28))
* **linter:** align C124 corpus behavior ([#551](https://github.com/ewhauser/shuck/issues/551)) ([0180c6e](https://github.com/ewhauser/shuck/commit/0180c6e4d5a785501b42779d9db8680d45fcc606))
* **linter:** align compat source closure policy ([#552](https://github.com/ewhauser/shuck/issues/552)) ([43975b9](https://github.com/ewhauser/shuck/commit/43975b9f740d5b7304a3aae7fabe50c622d17e6d))
* **linter:** clear C063 corpus divergences ([#577](https://github.com/ewhauser/shuck/issues/577)) ([e776812](https://github.com/ewhauser/shuck/commit/e776812170a7a0c2ad5d34eda45fdc823423b4f3))
* **linter:** eliminate C006 corpus divergences ([#574](https://github.com/ewhauser/shuck/issues/574)) ([0511db8](https://github.com/ewhauser/shuck/commit/0511db8d17858bf2dc21c7a34c2a509e534cec3d))
* **linter:** generalize C156 reference candidates ([#569](https://github.com/ewhauser/shuck/issues/569)) ([1ca7fad](https://github.com/ewhauser/shuck/commit/1ca7fadd9cbf97c51da2943a8311f04955a29b2a))
* **linter:** improve C063 ShellCheck compatibility ([#570](https://github.com/ewhauser/shuck/issues/570)) ([a289b46](https://github.com/ewhauser/shuck/commit/a289b46a1207021f5da7399ecf4628b20b6cc165))
* **linter:** improve S001 ShellCheck parity ([#576](https://github.com/ewhauser/shuck/issues/576)) ([16e766e](https://github.com/ewhauser/shuck/commit/16e766e0fc2b038411a053d1a649dbd1077ce8c6))
* **linter:** match xargs zero-option parity ([#572](https://github.com/ewhauser/shuck/issues/572)) ([4e2545e](https://github.com/ewhauser/shuck/commit/4e2545eb8ef13421cc50e3488a64a44f072e4699))
* **linter:** preserve C006 reports after subscript reads ([#555](https://github.com/ewhauser/shuck/issues/555)) ([a6310f6](https://github.com/ewhauser/shuck/commit/a6310f6bca0683cc114a991dd859b74e2c140682))
* **linter:** reduce C124 corpus divergences ([#544](https://github.com/ewhauser/shuck/issues/544)) ([b306cf5](https://github.com/ewhauser/shuck/commit/b306cf56632de70efeeef8cfd0be7432b2b54ce7))
* **linter:** reduce S001 false positives ([#547](https://github.com/ewhauser/shuck/issues/547)) ([139a884](https://github.com/ewhauser/shuck/commit/139a884821ab8f20edaf772c2f9f85c32a329831))
* **linter:** remove project-specific ambient contracts ([#571](https://github.com/ewhauser/shuck/issues/571)) ([c0858a6](https://github.com/ewhauser/shuck/commit/c0858a6be375fb7b1fa91c37d178924b1ca0f71c))
* **linter:** report C006 indexed subscript keys ([#553](https://github.com/ewhauser/shuck/issues/553)) ([d6e72f2](https://github.com/ewhauser/shuck/commit/d6e72f2793989510e5b07b305c5911fbfbce750a))
* **linter:** report declaration-only C001 targets ([#546](https://github.com/ewhauser/shuck/issues/546)) ([13bc56e](https://github.com/ewhauser/shuck/commit/13bc56e7d34fce709c6f237541255220844c9346))
* **linter:** report S004 in command wrapper targets ([#545](https://github.com/ewhauser/shuck/issues/545)) ([a29d911](https://github.com/ewhauser/shuck/commit/a29d911bf5d822770350804d575c6be26db59534))


### Performance

* **linter:** finish indexed fact arenas ([#575](https://github.com/ewhauser/shuck/issues/575)) ([9d0b0c1](https://github.com/ewhauser/shuck/commit/9d0b0c1c6debeaa8c0e1c93d7c0dd71e85bbe139))
* **linter:** pack facts into indexed arenas ([#538](https://github.com/ewhauser/shuck/issues/538)) ([e1d7f27](https://github.com/ewhauser/shuck/commit/e1d7f27ce2af599dd2506ce74b24a05f96f05ac5))
* **linter:** reduce fact traversal overhead ([#557](https://github.com/ewhauser/shuck/issues/557)) ([4ce42ec](https://github.com/ewhauser/shuck/commit/4ce42ecf027bd61456888077c9fe625290056c00))
* **linter:** reduce scratch allocation churn ([#564](https://github.com/ewhauser/shuck/issues/564)) ([c33046c](https://github.com/ewhauser/shuck/commit/c33046c33f3716dc139333339488920d08ed628c))
* **linter:** reuse analyzed path set ([#550](https://github.com/ewhauser/shuck/issues/550)) ([213ba04](https://github.com/ewhauser/shuck/commit/213ba04a3ddb2291f074c92c4d06086ba155c45f))
* **linter:** trim fact graph allocations ([#560](https://github.com/ewhauser/shuck/issues/560)) ([655d2fe](https://github.com/ewhauser/shuck/commit/655d2fea251d3609a3e43e4e158b78548c5ad2f4))
* **parser:** avoid brace scan allocations ([#561](https://github.com/ewhauser/shuck/issues/561)) ([d7c91e1](https://github.com/ewhauser/shuck/commit/d7c91e1742642fd299cab4f7e29af3a49dd32057))
* **parser:** reduce checkpoint allocations ([#566](https://github.com/ewhauser/shuck/issues/566)) ([ff95f65](https://github.com/ewhauser/shuck/commit/ff95f654f28cf1ac5ecc7996009d435c3f9bee02))
* **parser:** reduce word construction allocations ([#563](https://github.com/ewhauser/shuck/issues/563)) ([42d953d](https://github.com/ewhauser/shuck/commit/42d953d1d2882a904454a3755effd116c258fa6c))
* **parser:** reduce word subscript allocations ([#565](https://github.com/ewhauser/shuck/issues/565)) ([3da8583](https://github.com/ewhauser/shuck/commit/3da85831a9c13e913dbe6947ec06826c0567569c))
* **semantic:** reduce CFG vector allocations ([#562](https://github.com/ewhauser/shuck/issues/562)) ([5b359be](https://github.com/ewhauser/shuck/commit/5b359be6adcd3e3325aa456e8ed585e3c49be3e1))
* **semantic:** reuse dataflow bitset buffers ([#558](https://github.com/ewhauser/shuck/issues/558)) ([1aeb3fd](https://github.com/ewhauser/shuck/commit/1aeb3fd75a2a9861282fb72a92ecff29bef4760d))


### Documentation

* refresh architecture and rule guidance ([#559](https://github.com/ewhauser/shuck/issues/559)) ([53f9b58](https://github.com/ewhauser/shuck/commit/53f9b58b8e6350ede68c19f5479168d83cc24bf2))
* **website:** add shellcheck repo conformance table ([#554](https://github.com/ewhauser/shuck/issues/554)) ([8831b8a](https://github.com/ewhauser/shuck/commit/8831b8a25da8f5cee4f27abefd8399d49036c0c1))

## [0.0.21](https://github.com/ewhauser/shuck/compare/v0.0.20...v0.0.21) (2026-04-24)


### Bug Fixes

* **cli:** include analyzed paths in check cache key ([#532](https://github.com/ewhauser/shuck/issues/532)) ([3a010c8](https://github.com/ewhauser/shuck/commit/3a010c8db2859939b1122b85b4adc62421a35c58))
* **linter:** add C006 parameter guard flow ([#539](https://github.com/ewhauser/shuck/issues/539)) ([9df2595](https://github.com/ewhauser/shuck/commit/9df25953d35eeeee0491123343c40a194343d169))
* **linter:** align C001 with ShellCheck corpus ([#501](https://github.com/ewhauser/shuck/issues/501)) ([b37f85b](https://github.com/ewhauser/shuck/commit/b37f85b26a51a5b14abb8cf38c07d625d40df7cb))
* **linter:** align C124 unreachable causes ([#533](https://github.com/ewhauser/shuck/issues/533)) ([0bc715e](https://github.com/ewhauser/shuck/commit/0bc715eda800435ff11cd684c5868caf6afd8457))
* **linter:** broaden ambient runtime contracts ([#541](https://github.com/ewhauser/shuck/issues/541)) ([01aabd0](https://github.com/ewhauser/shuck/commit/01aabd003c87bd6aa4d37021c62529b107300c79))
* **linter:** broaden C063 function reachability ([#537](https://github.com/ewhauser/shuck/issues/537)) ([3b6bde9](https://github.com/ewhauser/shuck/commit/3b6bde9c57e2d0909b4b88c0d9c997c858d33ea0))
* **linter:** improve S001 ShellCheck parity ([#521](https://github.com/ewhauser/shuck/issues/521)) ([24ad0a6](https://github.com/ewhauser/shuck/commit/24ad0a6067d9419a74f8cb6c6c3f1420c0e5c714))
* **linter:** match C063 nested function reachability ([#542](https://github.com/ewhauser/shuck/issues/542)) ([7f99c9d](https://github.com/ewhauser/shuck/commit/7f99c9df12ac2b239c9373fd10ca974cd19c1289))
* **linter:** skip C124 short-circuit exit guards ([#540](https://github.com/ewhauser/shuck/issues/540)) ([8fed78b](https://github.com/ewhauser/shuck/commit/8fed78b15bad71a6210f9e3d4f4efbb83adf9cef))
* recognize env -S shebangs ([#534](https://github.com/ewhauser/shuck/issues/534)) ([81438ac](https://github.com/ewhauser/shuck/commit/81438ac647c778675117f3d8b9472baf18af39ab))
* **semantic:** infer sourced helper parse profiles ([#535](https://github.com/ewhauser/shuck/issues/535)) ([5e912b6](https://github.com/ewhauser/shuck/commit/5e912b6161bc3e30c044ca5072922d3bc1cf8e1c))

## [0.0.20](https://github.com/ewhauser/shuck/compare/v0.0.19...v0.0.20) (2026-04-24)


### Bug Fixes

* **linter:** align C087 with SC2072 ([#526](https://github.com/ewhauser/shuck/issues/526)) ([6ad0b33](https://github.com/ewhauser/shuck/commit/6ad0b33a466c84a95d9ea1bfa560f2921c976e82))
* **linter:** align C091 with ShellCheck oracle ([#527](https://github.com/ewhauser/shuck/issues/527)) ([40eeb03](https://github.com/ewhauser/shuck/commit/40eeb038b93dec25d7e168efaeb51911c0064227))
* **linter:** align C123 with shellcheck ([#528](https://github.com/ewhauser/shuck/issues/528)) ([301f548](https://github.com/ewhauser/shuck/commit/301f548397d1d34a5ef31f7ce7ab8a2c714a85f1))
* **linter:** align C125 with ShellCheck ([#519](https://github.com/ewhauser/shuck/issues/519)) ([d5cfbec](https://github.com/ewhauser/shuck/commit/d5cfbecb387cf9fb2d414909cfa2afb66718fb0f))
* **linter:** align C133 with ShellCheck ([#514](https://github.com/ewhauser/shuck/issues/514)) ([df83710](https://github.com/ewhauser/shuck/commit/df83710ea8ade3b8f20eded17be73aa376fbced4))
* **linter:** align C156 with ShellCheck oracle ([#509](https://github.com/ewhauser/shuck/issues/509)) ([f72f33f](https://github.com/ewhauser/shuck/commit/f72f33fb71bf65eab2da8024b60b9c4b91297d5d))
* **linter:** align S016 echo substitution checks ([#518](https://github.com/ewhauser/shuck/issues/518)) ([f3fb209](https://github.com/ewhauser/shuck/commit/f3fb209b0795a95fb5dc1afad3ad2ccb45c3b712))
* **linter:** align S017 brace fanout behavior ([#516](https://github.com/ewhauser/shuck/issues/516)) ([544db2c](https://github.com/ewhauser/shuck/commit/544db2c278ae8f62347858627c6ab70507360988))
* **linter:** align S045 with shellcheck ([#512](https://github.com/ewhauser/shuck/issues/512)) ([7527115](https://github.com/ewhauser/shuck/commit/7527115604c2c4e13d7d6e87f840546ea39cc269))
* **linter:** align S057 with alias parameter oracle ([#520](https://github.com/ewhauser/shuck/issues/520)) ([2c2bb08](https://github.com/ewhauser/shuck/commit/2c2bb0885fd8a4210af94528dad4d4ceedb45a3e))
* **linter:** align S067 with ShellCheck ([#515](https://github.com/ewhauser/shuck/issues/515)) ([1ae864e](https://github.com/ewhauser/shuck/commit/1ae864e5624536dfb10c3a1e254247d4c5ddd53f))
* **linter:** align S070 with ShellCheck oracle ([#529](https://github.com/ewhauser/shuck/issues/529)) ([4ff3e76](https://github.com/ewhauser/shuck/commit/4ff3e7699032761082334e762c3cf7ef7b222a42))
* **linter:** align X035 named coproc parity ([#517](https://github.com/ewhauser/shuck/issues/517)) ([a1cc9c3](https://github.com/ewhauser/shuck/commit/a1cc9c30cfd43b6c09590e3edfab4d56ee10b2e7))


### Performance

* **parser:** retain compact AST command containers ([#525](https://github.com/ewhauser/shuck/issues/525)) ([d896a8c](https://github.com/ewhauser/shuck/commit/d896a8c12c06c336165e408bd17e2b535efb10b3))
* **parser:** stop over-reserving compound lists ([#524](https://github.com/ewhauser/shuck/issues/524)) ([c9ed99c](https://github.com/ewhauser/shuck/commit/c9ed99cd97ea46fe6404c868b6e84ba50b4750a0))


### Refactor

* **linter:** rename parse-result lint entrypoint ([#522](https://github.com/ewhauser/shuck/issues/522)) ([9088809](https://github.com/ewhauser/shuck/commit/908880943d766cda68889a5ae90c6ee6fba11b0d))

## [0.0.19](https://github.com/ewhauser/shuck/compare/v0.0.18...v0.0.19) (2026-04-23)


### Bug Fixes

* **linter:** align C061 command-name conformance ([#442](https://github.com/ewhauser/shuck/issues/442)) ([a342790](https://github.com/ewhauser/shuck/commit/a3427901ddd2f5fd433007d6db1146837711735c))
* **linter:** align C077 with ShellCheck oracle ([#478](https://github.com/ewhauser/shuck/issues/478)) ([f6fb010](https://github.com/ewhauser/shuck/commit/f6fb01051843c0faf9499b9bf085026b2ccd7dcd))
* **linter:** align C092 with shellcheck ([#499](https://github.com/ewhauser/shuck/issues/499)) ([efc90e2](https://github.com/ewhauser/shuck/commit/efc90e201f532cdafe7525a508eb39b8c9922b8e))
* **linter:** align C094 with ShellCheck ([#470](https://github.com/ewhauser/shuck/issues/470)) ([75c41fc](https://github.com/ewhauser/shuck/commit/75c41fcdf123413d103505c7fea471a064848a48))
* **linter:** align C094 with ShellCheck oracle ([#484](https://github.com/ewhauser/shuck/issues/484)) ([ac996a6](https://github.com/ewhauser/shuck/commit/ac996a6e5003258de2a4c5caf577f84d087942bf))
* **linter:** align C095 with ShellCheck ([#474](https://github.com/ewhauser/shuck/issues/474)) ([126e55e](https://github.com/ewhauser/shuck/commit/126e55e1ded20e2c30531e8941902f6bbf317497))
* **linter:** align C105 with shellcheck ([#495](https://github.com/ewhauser/shuck/issues/495)) ([9732a6b](https://github.com/ewhauser/shuck/commit/9732a6b77d076dfd4d42437480ad6bdb395a1d20))
* **linter:** align C121 variable-name suppression with shellcheck ([#451](https://github.com/ewhauser/shuck/issues/451)) ([6f1e384](https://github.com/ewhauser/shuck/commit/6f1e384a56f27a9353ac108ead24cadb3837ba5a))
* **linter:** align C124 unreachable parity ([#463](https://github.com/ewhauser/shuck/issues/463)) ([0e0c4e2](https://github.com/ewhauser/shuck/commit/0e0c4e27f4c4e371030d9ad21f1650789f0e3258))
* **linter:** align C133 with shellcheck rebinding semantics ([#489](https://github.com/ewhauser/shuck/issues/489)) ([7d9d97f](https://github.com/ewhauser/shuck/commit/7d9d97fe193c92c33edf838aec99fa6dc3498703))
* **linter:** align C150 loop spans with ShellCheck ([#507](https://github.com/ewhauser/shuck/issues/507)) ([f0c662a](https://github.com/ewhauser/shuck/commit/f0c662ad4032c3e2335d8abcbc34324a6546d8e3))
* **linter:** align C155 subshell side effects ([#485](https://github.com/ewhauser/shuck/issues/485)) ([b7520fa](https://github.com/ewhauser/shuck/commit/b7520fa32c46852b6678b85b147f46ca9835ca9a))
* **linter:** align C156 with oracle ([#482](https://github.com/ewhauser/shuck/issues/482)) ([17a5f90](https://github.com/ewhauser/shuck/commit/17a5f90d8321573889622bafaaa899b23263e47e))
* **linter:** align K001 with ShellCheck behavior ([#496](https://github.com/ewhauser/shuck/issues/496)) ([31cabc6](https://github.com/ewhauser/shuck/commit/31cabc616e419e4126405eba6919ae384021ac16))
* **linter:** align S004 subscript handling with shellcheck ([#450](https://github.com/ewhauser/shuck/issues/450)) ([cbe1840](https://github.com/ewhauser/shuck/commit/cbe184016ab143df5dd0a98b9b9feefa4dde0535))
* **linter:** align S008 with shellcheck oracle ([#475](https://github.com/ewhauser/shuck/issues/475)) ([ba3d4d1](https://github.com/ewhauser/shuck/commit/ba3d4d1309696e20cafaac9ea26b29a4994fb613))
* **linter:** align S015 and restore large-corpus parity ([#494](https://github.com/ewhauser/shuck/issues/494)) ([91f9683](https://github.com/ewhauser/shuck/commit/91f9683e275b3f8796612694b0f23e353f47c975))
* **linter:** align S019 with shellcheck ([#490](https://github.com/ewhauser/shuck/issues/490)) ([0cc3fd9](https://github.com/ewhauser/shuck/commit/0cc3fd9e64bf932c0d314e58a406c5d7717ee8a4))
* **linter:** align S020 with shellcheck ([#459](https://github.com/ewhauser/shuck/issues/459)) ([9a1927d](https://github.com/ewhauser/shuck/commit/9a1927daf0b337c2bcefeed4289317e16f39ccd2))
* **linter:** align S029 escaped template braces ([#471](https://github.com/ewhauser/shuck/issues/471)) ([ee74249](https://github.com/ewhauser/shuck/commit/ee74249c97b9a33a7c19cb1a3d5c783a458466f2))
* **linter:** align S038 with ShellCheck behavior ([#467](https://github.com/ewhauser/shuck/issues/467)) ([6cf6a25](https://github.com/ewhauser/shuck/commit/6cf6a2566021960d40b6b4b7edbe3a4d564a93ec))
* **linter:** align S041 function body checks with ShellCheck ([#481](https://github.com/ewhauser/shuck/issues/481)) ([b0bf89e](https://github.com/ewhauser/shuck/commit/b0bf89e3dc2bf14c7af260e716798929f0ad7c50))
* **linter:** align S044 with shellcheck ([#497](https://github.com/ewhauser/shuck/issues/497)) ([25adc28](https://github.com/ewhauser/shuck/commit/25adc2864244fa74f0041c864815be5710cae5d5))
* **linter:** align S047 with ShellCheck ([#503](https://github.com/ewhauser/shuck/issues/503)) ([1cf1d7f](https://github.com/ewhauser/shuck/commit/1cf1d7f5810705315bfcd088b74769a95240b5e9))
* **linter:** align S054 with shellcheck behavior ([#492](https://github.com/ewhauser/shuck/issues/492)) ([d905ffa](https://github.com/ewhauser/shuck/commit/d905ffaa153c61c227cdf31ed801267a1944aaef))
* **linter:** align S064 with ShellCheck ([#500](https://github.com/ewhauser/shuck/issues/500)) ([369a11b](https://github.com/ewhauser/shuck/commit/369a11b7211ea58c48edce9398dc65203cab85b3))
* **linter:** align S068 trap signal rule with oracle ([#479](https://github.com/ewhauser/shuck/issues/479)) ([956ed86](https://github.com/ewhauser/shuck/commit/956ed86251723f35bd7d6980aee167f7b4ebfbee))
* **linter:** align S076 with ShellCheck ([#476](https://github.com/ewhauser/shuck/issues/476)) ([6adc3b0](https://github.com/ewhauser/shuck/commit/6adc3b0ca7362e26161e1e1595b3c0d566a7c1c6))
* **linter:** align X004 spans with ShellCheck ([#498](https://github.com/ewhauser/shuck/issues/498)) ([005ddde](https://github.com/ewhauser/shuck/commit/005dddeb3899f60c74dc1ebec7d4a13215c0fbf8))
* **linter:** align X005 case fallthrough spans ([#510](https://github.com/ewhauser/shuck/issues/510)) ([0a0e73c](https://github.com/ewhauser/shuck/commit/0a0e73c33aedf21c51d8e1b8ab0c1c7e0f66eca7))
* **linter:** align X010 with ShellCheck ([#488](https://github.com/ewhauser/shuck/issues/488)) ([28145b2](https://github.com/ewhauser/shuck/commit/28145b27a7334c38b793f86aa0308321a9460692))
* **linter:** align X031 source scope with ShellCheck ([#502](https://github.com/ewhauser/shuck/issues/502)) ([f5582ad](https://github.com/ewhauser/shuck/commit/f5582ade098f292612b4e104f6936aed022001bf))
* **linter:** align X040 with shellcheck ([#487](https://github.com/ewhauser/shuck/issues/487)) ([a5e2292](https://github.com/ewhauser/shuck/commit/a5e2292996cec4de385dec71ff2329b8d7f95e21))
* **linter:** align X043 split modifiers with ShellCheck ([#473](https://github.com/ewhauser/shuck/issues/473)) ([b96b493](https://github.com/ewhauser/shuck/commit/b96b493a9294b52b1c020d62507f7184c3604de3))
* **linter:** align X080 with ShellCheck source directives ([#511](https://github.com/ewhauser/shuck/issues/511)) ([ff09fb9](https://github.com/ewhauser/shuck/commit/ff09fb932b685d13e7d8bba29d7263ff39d76cda))
* **linter:** align X081 with shellcheck ([#491](https://github.com/ewhauser/shuck/issues/491)) ([7aea68d](https://github.com/ewhauser/shuck/commit/7aea68da4f6e6c1012989bbd31ce0316945ff568))
* **linter:** avoid repeated scope scans in subshell facts ([#493](https://github.com/ewhauser/shuck/issues/493)) ([947961d](https://github.com/ewhauser/shuck/commit/947961d8054eb03f83cd68ec30e9fb78181fca65))
* **linter:** broaden C099 scalar array assignment detection ([#468](https://github.com/ewhauser/shuck/issues/468)) ([832bf91](https://github.com/ewhauser/shuck/commit/832bf918b62fa321ca229d40038472a891352098))
* **linter:** broaden X016 for non-portable sh builtins ([#458](https://github.com/ewhauser/shuck/issues/458)) ([aa2a4db](https://github.com/ewhauser/shuck/commit/aa2a4db2f2c9101a5e5bf21d22e601aea22fde77))
* **linter:** broaden X021 set -o portability ([#506](https://github.com/ewhauser/shuck/issues/506)) ([c2dca4b](https://github.com/ewhauser/shuck/commit/c2dca4bd39928ceea1dbfd55dc3e2e2d36e2db5b))
* **linter:** broaden X062 arithmetic operator coverage ([#457](https://github.com/ewhauser/shuck/issues/457)) ([8cf4621](https://github.com/ewhauser/shuck/commit/8cf46215f9134a420a6d8b65d6608e21ed79d636))
* **linter:** drop X065 for parameter expansion patterns ([#448](https://github.com/ewhauser/shuck/issues/448)) ([32c8033](https://github.com/ewhauser/shuck/commit/32c803352e984c65cac75d563d50ccccef5d5162))
* **linter:** eliminate S001 shellcheck divergences ([#464](https://github.com/ewhauser/shuck/issues/464)) ([96beb9d](https://github.com/ewhauser/shuck/commit/96beb9dd4cef46d08bef154721c5fdfca30c7850))
* **linter:** expand C100 array reference parity ([#480](https://github.com/ewhauser/shuck/issues/480)) ([c65d98d](https://github.com/ewhauser/shuck/commit/c65d98db94dc2af61bad37cdc5c899e669684e0e))
* **linter:** ignore continued echo spacing in S037 ([#449](https://github.com/ewhauser/shuck/issues/449)) ([9ce3a9c](https://github.com/ewhauser/shuck/commit/9ce3a9cbbe4a72061ea78abdf48da1d9b6ae47c1))
* **linter:** match ShellCheck S021 array splat handling ([#504](https://github.com/ewhauser/shuck/issues/504)) ([41c5c78](https://github.com/ewhauser/shuck/commit/41c5c78d108cfaeb017cd231194772d9ce08b9b3))
* **linter:** restore C124 parity without perf regression ([#508](https://github.com/ewhauser/shuck/issues/508)) ([c21ceb4](https://github.com/ewhauser/shuck/commit/c21ceb4219ff8f6f35a3564458a6d200432c4e8b))
* **linter:** skip X007 in regex operands ([#447](https://github.com/ewhauser/shuck/issues/447)) ([4f010ea](https://github.com/ewhauser/shuck/commit/4f010eaf68ebec62643bd929828bd04650d5c78d))
* **linter:** stop misclassifying arithmetic trims as X070 ([#455](https://github.com/ewhauser/shuck/issues/455)) ([d7cc148](https://github.com/ewhauser/shuck/commit/d7cc1486b029faad04e5510c6052bc1a62b9d17b))
* **linter:** tighten S001 nested substitution parity ([#439](https://github.com/ewhauser/shuck/issues/439)) ([71d588a](https://github.com/ewhauser/shuck/commit/71d588a61bae4300b46c7bb96ae5a14439feb86a))
* **report:** show metadata skips in large corpus HTML report ([#444](https://github.com/ewhauser/shuck/issues/444)) ([ed20544](https://github.com/ewhauser/shuck/commit/ed20544eb2b6e8f981d0d87ad787a72497b4cdd2))


### Performance

* **ast:** speed up static command name decoding ([#486](https://github.com/ewhauser/shuck/issues/486)) ([269ee84](https://github.com/ewhauser/shuck/commit/269ee84105f8daf96ab76b6ca6fa7ffea7cda2b1))


### Reverts

* **linter:** restore C124 macro benchmark performance ([#505](https://github.com/ewhauser/shuck/issues/505)) ([1e34593](https://github.com/ewhauser/shuck/commit/1e34593e515b06e34adcda2abaa73353adb953aa))


### Refactor

* **ast:** centralize static word text helper ([#462](https://github.com/ewhauser/shuck/issues/462)) ([61df36a](https://github.com/ewhauser/shuck/commit/61df36a023d9548389d1e76df220467ac93954b8))
* **linter:** clarify C087 dotted version policy ([#452](https://github.com/ewhauser/shuck/issues/452)) ([44ce6ac](https://github.com/ewhauser/shuck/commit/44ce6ac501be87a76039865eda75aa06ca626e7d))
* **linter:** move command normalization into facts ([#477](https://github.com/ewhauser/shuck/issues/477)) ([701c9eb](https://github.com/ewhauser/shuck/commit/701c9eb6d5c718372cc27781875eae357b013830))
* **linter:** move expansion analysis into facts ([#472](https://github.com/ewhauser/shuck/issues/472)) ([02c0ab4](https://github.com/ewhauser/shuck/commit/02c0ab488a85fb6d01e2cc7f57a73dde182facc9))
* **linter:** move traversal helpers into facts ([#483](https://github.com/ewhauser/shuck/issues/483)) ([85c9125](https://github.com/ewhauser/shuck/commit/85c91256566e1fdbdf18b838e5ee53107666fcd6))
* **linter:** move word classification into facts ([#469](https://github.com/ewhauser/shuck/issues/469)) ([8acf103](https://github.com/ewhauser/shuck/commit/8acf103940c0e665a7ea4cd13e24ab0fd84b40ef))
* **linter:** remove C110 ([#453](https://github.com/ewhauser/shuck/issues/453)) ([46c7c2b](https://github.com/ewhauser/shuck/commit/46c7c2b65b01fb7b2a3695cbabe91cb7c93217b6))
* **linter:** remove S063 ([#466](https://github.com/ewhauser/shuck/issues/466)) ([222f325](https://github.com/ewhauser/shuck/commit/222f3251826fec1ceb747459d1e9d87b62ec30ea))
* **linter:** split span helpers by owner ([#454](https://github.com/ewhauser/shuck/issues/454)) ([3d10446](https://github.com/ewhauser/shuck/commit/3d10446c59cdd34b7fc8134e9ba0d35c771a2f64))
* **linter:** split word helpers by layer ([#465](https://github.com/ewhauser/shuck/issues/465)) ([4b8371a](https://github.com/ewhauser/shuck/commit/4b8371ae5f9b4f6b6f8dd43a37e221d1544d5894))

## [0.0.18](https://github.com/ewhauser/shuck/compare/v0.0.17...v0.0.18) (2026-04-22)


### Features

* lint embedded GitHub Actions scripts ([#417](https://github.com/ewhauser/shuck/issues/417)) ([9182810](https://github.com/ewhauser/shuck/commit/9182810671ade2f001840bea907fb9a2c16b8072))


### Bug Fixes

* **c001:** eliminate shellcheck-only corpus divergences ([#429](https://github.com/ewhauser/shuck/issues/429)) ([476ae8f](https://github.com/ewhauser/shuck/commit/476ae8fabbc121306cc19cff68ade4c9fb4ff44a))
* **c001:** preserve array-like indirect targets in shellcheck compat mode ([#426](https://github.com/ewhauser/shuck/issues/426)) ([b04795b](https://github.com/ewhauser/shuck/commit/b04795bd9ec2ed7d86b8b33ee7257caabe624118))
* **linter:** add autofixes for C084, C085, C086, and C088 ([#432](https://github.com/ewhauser/shuck/issues/432)) ([9a11dd1](https://github.com/ewhauser/shuck/commit/9a11dd117e0b471bc63398152ea0ad82d5f14fc4))
* **linter:** add autofixes for X069, X055, and S023 ([#424](https://github.com/ewhauser/shuck/issues/424)) ([c1c6717](https://github.com/ewhauser/shuck/commit/c1c6717ff6d3c1e077b562c59898cdb9964a1e7c))
* **linter:** align corpus conformance through C012 ([#431](https://github.com/ewhauser/shuck/issues/431)) ([4453834](https://github.com/ewhauser/shuck/commit/445383446b510daffd3a5e018fe31d36aebb6509))
* **linter:** reduce S001 shellcheck divergences ([#430](https://github.com/ewhauser/shuck/issues/430)) ([b37259c](https://github.com/ewhauser/shuck/commit/b37259ccb25dc0c65023f973d613e2d36326cbe4))
* **linter:** remove corpus metadata and align conformance for nine rules ([#438](https://github.com/ewhauser/shuck/issues/438)) ([e4dfcb0](https://github.com/ewhauser/shuck/commit/e4dfcb0aa9c52631d0d408a91c9bef9193b954a5))


### Documentation

* **website:** add rules_lint compatibility guide ([#435](https://github.com/ewhauser/shuck/issues/435)) ([7d77dbe](https://github.com/ewhauser/shuck/commit/7d77dbeb3dcc55584dc1e9437f9370d045831e1e))
* **website:** use executable label in rules_lint example ([#436](https://github.com/ewhauser/shuck/issues/436)) ([3c7e92e](https://github.com/ewhauser/shuck/commit/3c7e92e81350ff071c5a32324d25af671f2c20a5))

## [0.0.17](https://github.com/ewhauser/shuck/compare/v0.0.16...v0.0.17) (2026-04-22)


### Bug Fixes

* **c001:** compat-gate indirect expansion targets ([#422](https://github.com/ewhauser/shuck/issues/422)) ([2cdc137](https://github.com/ewhauser/shuck/commit/2cdc137f1734a2bb24757c121e2b8a026a7cd027))
* **cli:** align default rule baseline with shellcheck compat ([#421](https://github.com/ewhauser/shuck/issues/421)) ([54b14dd](https://github.com/ewhauser/shuck/commit/54b14dd53a968a67c698239c46215c9f98eafd68))
* **cli:** use shellcheck metadata levels in compat mode ([#423](https://github.com/ewhauser/shuck/issues/423)) ([cb4f8d8](https://github.com/ewhauser/shuck/commit/cb4f8d8d9689a2896c7101eef084ecfd1496e4d7))
* **compat:** populate ShellCheck rule levels ([#420](https://github.com/ewhauser/shuck/issues/420)) ([be7810f](https://github.com/ewhauser/shuck/commit/be7810f1c1b398a5cd4e5ccda4c5451f5762bad9))
* **linter:** add autofixes for completed backlog rules ([#419](https://github.com/ewhauser/shuck/issues/419)) ([906d74b](https://github.com/ewhauser/shuck/commit/906d74bb7f19405338c535fc274da8a7d231fb98))

## [0.0.16](https://github.com/ewhauser/shuck/compare/v0.0.15...v0.0.16) (2026-04-21)


### Bug Fixes

* **linter:** report unread loop variables in C001 ([#414](https://github.com/ewhauser/shuck/issues/414)) ([14f9c0c](https://github.com/ewhauser/shuck/commit/14f9c0cca929b78b62b568be7cc203efe5968750))
* **linter:** stop flagging mapfile process substitution ([#416](https://github.com/ewhauser/shuck/issues/416)) ([c730cfb](https://github.com/ewhauser/shuck/commit/c730cfb88c99c2e91e7de70a40388798d50a6bd5))
* **linter:** treat self-referential initializers as reads ([#413](https://github.com/ewhauser/shuck/issues/413)) ([8cda0a1](https://github.com/ewhauser/shuck/commit/8cda0a1b4c79bf7f2aa8425444013ba84326dd6b))
* **semantic:** keep or-fallback reachable after conditional exit ([#415](https://github.com/ewhauser/shuck/issues/415)) ([0005f86](https://github.com/ewhauser/shuck/commit/0005f86a7e56d1aed4f8557e1b75b41367b2c2cd))

## [0.0.15](https://github.com/ewhauser/shuck/compare/v0.0.14...v0.0.15) (2026-04-21)


### Bug Fixes

* cargo install instructions ([#408](https://github.com/ewhauser/shuck/issues/408)) ([4029b81](https://github.com/ewhauser/shuck/commit/4029b81af2a1219835832d2e767497ac82216b59))
* **linter:** ignore unused for-loop counters in C001 ([#410](https://github.com/ewhauser/shuck/issues/410)) ([3ff60ec](https://github.com/ewhauser/shuck/commit/3ff60ecfaba660caf32f62fd6c8d5aa14f20082c))
* **linter:** suppress C001 on intentional empty clears ([#409](https://github.com/ewhauser/shuck/issues/409)) ([3740969](https://github.com/ewhauser/shuck/commit/3740969b159f536d204704c123f13b4a68d06427))

## [0.0.14](https://github.com/ewhauser/shuck/compare/v0.0.13...v0.0.14) (2026-04-21)


### Bug Fixes

* **main:** reduce duplicate C001 reports ([#378](https://github.com/ewhauser/shuck/issues/378)) ([d947cd7](https://github.com/ewhauser/shuck/commit/d947cd7ea617ccd108fd7c1509495eae8d9a365b))

## [0.0.13](https://github.com/ewhauser/shuck/compare/v0.0.12...v0.0.13) (2026-04-21)


### Features

* **release:** publish shuck to homebrew tap ([#399](https://github.com/ewhauser/shuck/issues/399)) ([b0d66dd](https://github.com/ewhauser/shuck/commit/b0d66dd4877e80de94a0a3ed14ef4fee4b383ab5))


### Refactor

* remove non-test unwrap-style calls ([#401](https://github.com/ewhauser/shuck/issues/401)) ([6df705b](https://github.com/ewhauser/shuck/commit/6df705b0aeae5a00bb3d7fcc97c09346adff4fd9))

## [0.0.12](https://github.com/ewhauser/shuck/compare/v0.0.11...v0.0.12) (2026-04-21)


### Documentation

* prepare repo for public OSS release ([#392](https://github.com/ewhauser/shuck/issues/392)) ([20f5335](https://github.com/ewhauser/shuck/commit/20f5335ba60cdc1646045d40f1be1c14681047ad))


### Refactor

* remove non-test unwraps ([#397](https://github.com/ewhauser/shuck/issues/397)) ([0b1b78f](https://github.com/ewhauser/shuck/commit/0b1b78f049823669fabd0b0f7ce46a7b78c5a8b6))
* **semantic:** remove deferred function unsafe dereference ([#394](https://github.com/ewhauser/shuck/issues/394)) ([1b4968f](https://github.com/ewhauser/shuck/commit/1b4968fa70dd2ae94d062458655d196c6d9c75e6))

## [0.0.11](https://github.com/ewhauser/shuck/compare/v0.0.10...v0.0.11) (2026-04-21)


### Miscellaneous

* release 0.0.11 ([#388](https://github.com/ewhauser/shuck/issues/388)) ([6593025](https://github.com/ewhauser/shuck/commit/65930257fccd90687651cd7fbb5df173b9401ce5))

## Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

This changelog is generated and maintained by [release-please](https://github.com/googleapis/release-please) from [Conventional Commit](https://www.conventionalcommits.org/) messages on `main`. Do not edit it by hand.
