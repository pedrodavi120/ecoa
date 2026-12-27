# Padrões e referências

Ecoa não declara conformidade completa com formatos proprietários nem realiza classificação biológica. Esta tabela documenta a relação entre o código atual, normas técnicas e literatura de pesquisa.

| Referência | Uso no projeto | Estado |
| --- | --- | --- |
| [RIFF — Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-) | Estrutura de chunk, padding e limites de arquivo | Implementado para RIFF/WAVE clássico |
| [WAVE — McGill Audio Formats](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html) | `PCM`, `IEEE_FLOAT` e `WAVE_FORMAT_EXTENSIBLE` | Implementado (validação de `SubFormat`, `valid_bits_per_sample`, taxa de bytes e alinhamento) |
| [GUANO specification](https://github.com/riggsd/guano-spec/blob/master/guano_specification.md) | Detecção de presença de metadados e marcadores de localização | Apenas detecção de presença (`LOCATION_METADATA_PRESENT`), sem leitura/exportação de valores |
| [QUT Ecoacoustics EMU](https://github.com/QutEcoacoustics/emu) | Motivação de pré-voo, listas por `stdin` e problemas de campo | Referência de fluxo (issues #424 e #425) |
| Branding et al. (2023), *InsectSound1000*, *Scientific Data* (`Jelt0/InsectSound1000Tools`) | Filtragem passa-alta e energia em janelas para sinais acústicos de insetos | Embasamento das métricas de bandas e atividade transiente |
| [*HumBugDB*](https://github.com/HumBug-Mosquito/HumBugDB) | Desafios de ruído de campo em detecção acústica de insetos | Embasamento de SNR dinâmico e triagem antes de inferência |
| SolloAgro / ESALQ-USP & Embrapa | Armadilhas inteligentes e monitoramento remoto no MIP | Contexto de aplicação dos perfis `trap-acoustic` e `trap-vibration` |

Novas integrações devem registrar a referência consultada, cobrir casos de privacidade e incluir testes sintéticos antes de serem anunciadas como suportadas.
