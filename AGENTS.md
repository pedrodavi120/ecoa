# Instruções para agentes

- Leia `README.md`, `docs/architecture.md`, `docs/privacy.md` e o ADR pertinente antes de mudar parser ou saída.
- Preserve o comportamento local: nenhum envio de áudio, telemetria ou leitura de amostras.
- Não inclua gravações reais, coordenadas, nomes de locais sensíveis ou credenciais em arquivos e fixtures.
- Dados sintéticos de WAV devem ser montados em testes; não adicione uma pasta `data/` de demonstração.
- Quando mudar o JSON Lines, atualize a referência CLI e discuta versionamento antes da implementação.
- Verifique `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test`.
