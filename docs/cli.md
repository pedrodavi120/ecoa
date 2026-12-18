# Referência da CLI

## `ecoa audit <file.wav|directory>`

Audita um arquivo ou percorre uma pasta recursivamente. Em pasta, somente arquivos regulares com extensão `.wav` (sem distinção de maiúsculas) são selecionados; links simbólicos não são seguidos e a ordem é lexicográfica. Um arquivo indicado diretamente é processado independentemente da extensão.

## `ecoa audit --file-list <path|->`

Lê uma lista UTF-8 com um caminho por linha. `-` lê a lista por `stdin`. Linhas vazias e comentários que começam com `#` após espaços são ignorados. Os caminhos são relativos ao diretório atual, não ao local do arquivo de lista. Ordem e repetições são preservadas.

## Formato e severidade

`--format text` (padrão) imprime resumo e achados legíveis. `--format jsonl` imprime um objeto JSON independente por arquivo, incluindo arquivos inválidos. Sucesso válido tem `status: ok`; achados de risco limitado têm `status: warning`; falha verificável tem `status: error`. Campos incluem `file`, `status`, parâmetros de áudio (`channels`, `sample_rate_hz`, `bit_depth`, `frames`, `duration_seconds`) e, para problemas, `code` e `message`.

Códigos atuais:

| Código | Severidade | Condição |
| --- | --- | --- |
| `WAV_INVALID` | error | Contêiner ou formato rejeitado, incluindo leitura incompleta |
| `FILE_EMPTY` | error | Arquivo de tamanho zero |
| `NO_AUDIO_FRAMES` | error | Dados PCM sem nenhum quadro completo |
| `PCM_CONSTANT` | warning | Todos os quadros PCM comparados são byte a byte idênticos |

`PCM_CONSTANT` não prova silêncio ou defeito. Pode sinalizar canal desconectado, gravação parada ou captura de silêncio; a decisão fica com a equipe de pesquisa.

## Códigos de saída

| Código | Significado |
| --- | --- |
| `0` | Nenhum erro; avisos não bloqueiam por padrão |
| `1` | Um ou mais erros, ou aviso sob `--fail-on-warning` |
| `2` | Uso inválido, formato desconhecido ou falha ao ler uma entrada/lista |

`--fail-on-warning` está disponível para entrada por arquivo ou pasta com `--format jsonl`. Saída JSONL usa `stdout`; diagnóstico fatal de argumentos ou leitura da lista usa `stderr`.

## Exemplos

```sh
ecoa audit ./deployment --format jsonl
ecoa audit recording.wav
ecoa audit --file-list manifest.txt --format jsonl
cat manifest.txt | ecoa audit --file-list - --format jsonl
```

Relatórios de lista podem conter caminhos fornecidos pelo usuário. Evite anexá-los a CI público se revelarem estrutura de diretórios, locais de coleta ou nomes de campanhas. O objeto JSON ainda não tem número de versão; campos de saída são considerados contrato 0.x e podem mudar antes de uma versão estável.
