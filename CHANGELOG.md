# Changelog

Mudanças relevantes para usuários são registradas aqui por versão.

## Unreleased

- **Arquitetura modular** em `src/wav.rs`, `src/signal.rs`, `src/audit.rs`, `src/cli.rs` e `src/main.rs`, mantendo zero dependências externas e `unsafe_code = "forbid"`.
- **I/O bufferizado** com `BufReader` de 64 KiB e leitura do chunk `data` em blocos múltiplos de `block_align`.
- **Novos formatos WAV**: suporte a `WAVE_FORMAT_IEEE_FLOAT` (32/64-bit) e `WAVE_FORMAT_EXTENSIBLE` (`0xFFFE`, PCM/Float) com validação de `valid_bits_per_sample` e `SubFormat` GUID.
- **Métricas físicas em streaming ($O(1)$ memória)**: `dc_offset`, `peak`/`rms` (amplitude e dBFS), `crest_factor_db`, `clipped_samples`/`clipped_runs`/`clipping_ratio`, `zero_crossing_rate_hz`, histograma de 20 ms (`noise_floor_dbfs`, `active_level_dbfs`, `estimated_snr_db`, `activity_ratio`) e partição de energia em três bandas (`< 100 Hz`, `100–8000 Hz`, `> 8000 Hz`).
- **Perfis de auditoria para armadilhas inteligentes**: `ecoacoustic`, `trap-acoustic` e `trap-vibration`, com overrides via CLI (`--min-duration`, `--min-sample-rate`, `--max-clipping-ratio`, `--max-dc-offset`).
- **Privacidade de metadados embarcados**: detecção de presença de `guan` (GUANO), `bext` e `LIST`/`INFO` e alerta `LOCATION_METADATA_PRESENT` sob `--check-privacy`, sem nunca exibir coordenadas.
- **CLI flexível e JSONL `0.2`**: flags em qualquer ordem, `--fail-on-warning` em todos os modos (`audit` de arquivo/pasta/`--file-list`, texto e JSONL), `-V`/`--version`, e campo `schema_version: "0.2"` mantendo compatibilidade com os campos de topo `0.1`.
- **Testes sintéticos**: cobertura unitária de formatos, métricas físicas, privacidade e testes de integração CLI em `tests/cli_integration.rs`.
- **ADR-002**: justificativa científica e escopo para armadilhas acústicas/vibracionais.

### Histórico inicial

- Reformulado como pré-voo de arquivos ecoacústicos para detectar falhas antes da análise.
- Adicionados comandos de auditoria para arquivo, diretório e listas UTF-8/`stdin`, com texto e JSONL.
- Detectados arquivos vazios, WAVs inválidos e quadros PCM constantes (aviso conservador).
- Mantida inspeção de metadados em `inspect`; `scan` continua como alias JSONL legado.
