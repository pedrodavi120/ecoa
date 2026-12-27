<p align="center"><img src="assets/cover.png" alt="Ecoa" width="100%"></p>

<p align="center"><img src="assets/logo-horizontal.png" alt="Ecoa" width="240"></p>

<p align="center"><strong>Encontre gravações quebradas, saturadas ou ruidosas antes de gastar horas analisando.</strong></p>

Ecoa é um pré-voo local, offline e sem dependências externas para equipes de **ecoacústica** e **armadilhas inteligentes acústicas/vibracionais** (sensores MEMS e piezoelétricos no Manejo Integrado de Pragas). Ele percorre gravações WAV em streaming e sinaliza arquivos vazios, inválidos, constantes, com clipping, DC offset elevado, dominância de baixa frequência, baixa atividade dinâmica ou marcadores de geolocalização embutidos.

Ecoa não classifica espécies, não estima biodiversidade nem tenta reparar ou apagar arquivos. Uma gravação constante ou de baixa atividade pode ser silêncio legítimo; os sinais são avisos de triagem para revisão, não diagnósticos biológicos.

## Em 30 segundos

Requer Rust 1.75+.

```sh
cargo install --path .
ecoa audit ./recordings --format jsonl
```

Perfis prontos para armadilhas inteligentes acústicas (MEMS / *wingbeat*) e vibracionais (piezo / substrato / grãos):

```sh
ecoa audit ./recordings --profile trap-acoustic --format jsonl
ecoa audit ./recordings --profile trap-vibration --check-privacy --format jsonl --fail-on-warning
```

Para um inventário explícito de arquivos, inclusive por `stdin`:

```sh
ecoa audit --file-list recordings.txt --format jsonl
find ./recordings -name '*.wav' | ecoa audit --file-list - --profile trap-acoustic --format jsonl
```

A lista usa um caminho por linha; linhas vazias e comentários iniciados por `#` são ignorados. Caminhos são resolvidos a partir do diretório atual. Ecoa não segue links simbólicos ao percorrer uma pasta.

## O que é verificado

- Estrutura e limites do RIFF/WAVE, chunks `fmt ` e `data`, alinhamento e tamanho declarado.
- **PCM inteiro** (8, 16, 24 ou 32 bits), **IEEE Float** (32 ou 64 bits) e **`WAVE_FORMAT_EXTENSIBLE`** (`0xFFFE`, PCM ou Float).
- Arquivo vazio (`FILE_EMPTY`) ou sem quadros completos (`NO_AUDIO_FRAMES`).
- Quadros PCM byte a byte constantes (`PCM_CONSTANT`).
- **Métricas físicas em streaming ($O(1)$ memória):**
  - `dc_offset` (deriva piezoelétrica / bias de ADC).
  - `peak_amplitude`/`peak_dbfs`, `rms_amplitude`/`rms_dbfs`, `crest_factor_db` (pico/RMS para diferenciar impulsos transientes de ruído estacionário).
  - `clipped_samples`, `clipped_runs` (`>= 3` amostras saturadas consecutivas por canal) e `clipping_ratio`.
  - `zero_crossing_rate_hz`.
  - `noise_floor_dbfs` (p20), `active_level_dbfs` (p95), `estimated_snr_db` e `activity_ratio` via histograma fixo em janelas de 20 ms.
  - Partição de energia em três bandas via filtros Butterworth biquad de 2ª ordem: `< 100 Hz` (vento/estrutural), `100–8000 Hz` (banda de insetos/*wingbeat*/estridulação) e `> 8000 Hz` (alta frequência/ultrassom).
- **Privacidade de metadados embarcados:** detecta presença de `guan` (GUANO), `bext` e `LIST`/`INFO` e alerta com `LOCATION_METADATA_PRESENT` (sob `--check-privacy`) sem nunca ler ou exibir coordenadas.
- Saída JSONL versionada (`"schema_version": "0.2"`), compatível com os campos de topo do corte `0.1`.

Nada é enviado pela rede, alterado ou apagado. A leitura usa `BufReader` de 64 KiB e não armazena o áudio na memória.

## CI

```sh
ecoa audit ./recordings --profile trap-acoustic --format jsonl --fail-on-warning
```

`0` indica ausência de erros bloqueantes (avisos não falham por padrão); `1` indica arquivo problemático ou aviso com `--fail-on-warning`; `2` indica uso inválido ou erro fatal ao abrir a entrada/lista. Nomes de arquivo podem conter local ou campanha; revise antes de publicar artefatos de CI.

## Limites conhecidos

Ecoa suporta RIFF/WAVE little-endian (PCM inteiro, IEEE Float e Extensible PCM/Float). Não aceita codecs comprimidos (ADPCM), RIFX big-endian ou RF64. As métricas físicas de sinal não substituem validação de campo nem identificam espécies.

A motivação original veio de pedidos públicos no [EMU para detectar arquivos vazios](https://github.com/QutEcoacoustics/emu/issues/425) e aceitar listas por `stdin` ([issue #424](https://github.com/QutEcoacoustics/emu/issues/424)), expandida com achados da literatura e projetos abertos de monitoramento acústico/vibracional de pragas (SolloAgro/ESALQ, Embrapa, *InsectSound1000*, *HumBugDB*, biotremologia MEMS/piezo e GUANO).

## Documentação

- [CLI, perfis, métricas JSONL e códigos de saída](docs/cli.md)
- [Formatos e verificações exatas](docs/supported-formats.md)
- [Privacidade e dados de campo](docs/privacy.md)
- [Arquitetura e limites de memória](docs/architecture.md)
- [Padrões e referências](docs/standards-and-references.md)
- [Glossário](docs/glossary.md)
- [ADR-001: escopo local e sem classificação](docs/decisions/ADR-001-scope.md)
- [ADR-002: métricas físicas de pré-voo e perfis para armadilhas](docs/decisions/ADR-002-signal-preflight-and-traps.md)
- [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Contribuição](CONTRIBUTING.md)

## Desenvolvimento

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Os testes constroem arquivos WAV sintéticos em código dentro de `tests/` ou módulos `#[cfg(test)]` usando `std::env::temp_dir()`. Não adicione gravações de pesquisa ao repositório. Consulte [AGENTS.md](AGENTS.md) e [SECURITY.md](SECURITY.md).

## Licença

MIT. Veja [LICENSE](LICENSE).
