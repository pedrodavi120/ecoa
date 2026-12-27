# Formatos suportados

## Entrada atual

O parser aceita contêiner **RIFF little-endian** com tipo `WAVE`, um único chunk `fmt ` e um único chunk `data`:

| `wFormatTag` | Tipo | Profundidades aceitas |
| --- | --- | --- |
| `0x0001` | `WAVE_FORMAT_PCM` (inteiro little-endian) | 8, 16, 24 ou 32 bits |
| `0x0003` | `WAVE_FORMAT_IEEE_FLOAT` | 32 ou 64 bits |
| `0xFFFE` | `WAVE_FORMAT_EXTENSIBLE` (`cbSize >= 22`, `SubFormat` PCM ou IEEE Float) | Mesmas acima; valida `1 <= valid_bits_per_sample <= bit_depth` |

O leitor verifica tamanho declarado, limites dos chunks, padding de palavra, taxa de bytes, alinhamento de bloco e se o chunk `data` termina em um quadro completo.

## Chunks de metadados inspecionados (apenas presença)

Sem armazenar nem expor texto bruto, o scanner inspeciona de forma limitada (até 64 KiB por chunk):

- `guan` (GUANO): marca `has_guano` e verifica de modo case-insensitive a presença de `loc position:`, `loc elevation:`, `gps:`, `latitude:`, `longitude:`.
- `bext` (Broadcast Wave Format): marca `has_bext`.
- `LIST` com tipo `INFO`: marca `has_list_info` e verifica de modo case-insensitive a presença de `gps`, `lat`, `lon`, `location:`.

Outros chunks desconhecidos são ignorados.

## Ainda não suportado

- ADPCM ou outros codecs comprimidos.
- `WAVE_FORMAT_EXTENSIBLE` com `SubFormat` diferente de PCM/IEEE Float.
- RIFX big-endian e RF64.
- Extração ou edição de campos BWF, iXML ou GUANO.
- Arquivos com múltiplos chunks `fmt ` ou `data`.

## Base técnica

O parser segue a estrutura RIFF descrita pela [documentação de RIFF da Microsoft](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-) e os campos WAVE/EXTENSIBLE descritos por [McGill Audio Formats](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html).
