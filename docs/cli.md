# Referência da CLI

## Comandos

```sh
ecoa audit <file.wav|directory> [opções]
ecoa audit --file-list <path|-> [opções]
ecoa inspect <file.wav> [--format text|jsonl]
ecoa scan <file.wav|directory> [opções]   # alias legado para JSONL
```

Em pasta, somente arquivos regulares com extensão `.wav` (case-insensitive) são selecionados; links simbólicos não são seguidos e a ordem é lexicográfica. Em `--file-list`, `-` lê de `stdin`; linhas vazias e comentários `#` são ignorados; caminhos são relativos ao diretório atual.

## Opções de `audit` / `scan`

Flags podem ser passadas em qualquer ordem; overrides explícitos prevalecem sobre o perfil escolhido.

| Opção | Descrição |
| --- | --- |
| `--format <text\|jsonl>` | Formato de saída (`text` padrão em `audit`; `jsonl` em `inspect`/`scan`) |
| `--profile <nome>` | `ecoacoustic` (padrão), `trap-acoustic` ou `trap-vibration` |
| `--fail-on-warning` | Retorna código `1` quando houver qualquer aviso |
| `--check-privacy` | Emite `LOCATION_METADATA_PRESENT` se marcadores de localização forem detectados (sem exibir valores) |
| `--min-duration <seg>` | Duração mínima esperada em segundos (número finito `>= 0`) |
| `--min-sample-rate <hz>` | Taxa de amostragem mínima esperada em Hz (`> 0`) |
| `--max-clipping-ratio <f>` | Razão máxima de amostras clippadas em `[0.0, 1.0]` |
| `--max-dc-offset <f>` | DC offset absoluto máximo em `[0.0, 1.0]` |
| `-V`, `--version` | Exibe versão da CLI |
| `-h`, `--help` | Exibe ajuda |

## Perfis de auditoria

| Parâmetro | `ecoacoustic` | `trap-acoustic` | `trap-vibration` |
| --- | --- | --- | --- |
| `max_clipping_ratio` | `0.01` | `0.005` | `0.005` |
| `min_clipped_runs` | `5` | `3` | `3` |
| `max_dc_offset` | `0.05` | `0.03` | `0.02` |
| `min_sample_rate_hz` | — | `8000` | `4000` |
| `max_low_freq_ratio` (`< 100 Hz`) | — | `0.85` | `0.85` |
| `check_transient_activity` | não | sim | sim |

## Códigos de achado

| Código | Severidade | Condição |
| --- | --- | --- |
| `WAV_INVALID` | error | Contêiner, formato ou leitura rejeitados |
| `FILE_EMPTY` | error | Arquivo com tamanho zero |
| `NO_AUDIO_FRAMES` | error | Chunk `data` sem nenhum quadro completo |
| `PCM_CONSTANT` | warning | Todos os quadros são byte a byte idênticos |
| `SIGNAL_CLIPPING` | warning | `clipping_ratio > max_clipping_ratio` ou `clipped_runs >= min_clipped_runs` |
| `DC_OFFSET_HIGH` | warning | `abs(dc_offset) > max_dc_offset` |
| `LOW_SAMPLE_RATE` | warning | `sample_rate_hz < min_sample_rate_hz` |
| `SHORT_DURATION` | warning | `duration_seconds < min_duration_seconds` |
| `LOW_FREQUENCY_DOMINATED` | warning | `!constant_pcm`, `rms_dbfs > -90` e energia `< 100 Hz` acima do limite |
| `NO_TRANSIENT_ACTIVITY` | warning | `!constant_pcm`, `duration >= 0.5s`, `estimated_snr_db < 6` e `crest_factor_db < 9` |
| `LOCATION_METADATA_PRESENT` | warning | `--check-privacy` ativo e marcadores de localização detectados em `guan`/`LIST/INFO` |

## Contrato JSONL (`schema_version: "0.2"`)

Cada linha é um objeto JSON independente sem `NaN` nem `Infinity`:

- Campos compatíveis com `0.1`: `file`, `status` (`ok`/`warning`/`error`), `channels`, `sample_rate_hz`, `bit_depth`, `frames`, `duration_seconds`, e `code`/`message` (do achado principal, quando houver).
- Novos campos em `0.2`: `schema_version`, `profile`, `encoding` (`pcm_int` | `ieee_float`), `valid_bits_per_sample`, `signal`, `metadata` e `findings`.
- `signal`: `constant_pcm`, `dc_offset`, `peak_amplitude`, `peak_dbfs`, `rms_amplitude`, `rms_dbfs`, `crest_factor_db`, `clipped_samples`, `clipped_runs`, `clipping_ratio`, `zero_crossing_rate_hz`, `noise_floor_dbfs`, `active_level_dbfs`, `estimated_snr_db`, `activity_ratio`, `low_freq_energy_ratio`, `insect_band_energy_ratio`, `high_freq_energy_ratio`.
- `metadata`: `has_guano`, `has_bext`, `has_list_info`, `location_metadata_detected`.

## Códigos de saída

| Código | Significado |
| --- | --- |
| `0` | Nenhum erro; avisos não bloqueiam por padrão |
| `1` | Um ou mais erros, ou aviso sob `--fail-on-warning` |
| `2` | Uso inválido, flag desconhecida ou falha ao ler diretório/lista |

## Exemplos

```sh
ecoa audit ./deployment --format jsonl
ecoa audit recording.wav --profile trap-acoustic
ecoa audit --file-list manifest.txt --profile trap-vibration --check-privacy --format jsonl --fail-on-warning
find ./campo -name '*.wav' | ecoa audit --file-list - --min-duration 1.0 --format jsonl
```
