# Padrões e referências

Ecoa não declara conformidade completa com formatos de áudio de pesquisa. Esta tabela documenta a relação entre o código atual e padrões externos.

| Referência | Uso no projeto | Estado |
| --- | --- | --- |
| [RIFF — Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-) | Estrutura de chunk e tamanho de arquivo | Subconjunto necessário para PCM/WAVE implementado |
| [WAVE — McGill Audio Formats](https://www.mmsp.ece.mcgill.ca/Documents/AudioFormats/WAVE/WAVE.html) | Campos de formato PCM e dados WAVE | Usado para verificar relações de byte rate, block alignment e amostras |
| [GUANO specification](https://github.com/riggsd/guano-spec/blob/master/guano_specification.md) | Possível interoperabilidade futura com metadados de gravações de morcegos | Não implementado; requer decisão de privacidade antes de leitura/exportação |

Formatos e normas são versionados fora deste projeto. Uma nova integração deve registrar a versão consultada, cobrir campos sensíveis e adicionar casos de conformidade sintéticos antes de ser anunciada como suportada.
