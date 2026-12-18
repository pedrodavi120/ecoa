# Referência da CLI

## `ecoa inspect <file.wav>`

Lê um único arquivo e imprime um objeto JSON em `stdout` quando o contêiner é válido. O campo `file` contém somente o nome do arquivo, nunca o caminho absoluto.

## `ecoa scan <directory>`

Percorre subdiretórios, encontra arquivos com extensão `.wav` (case-insensitive), ordena os caminhos relativos e inspeciona cada arquivo. Links simbólicos não são seguidos. Arquivos inválidos recebem diagnóstico em `stderr`; os arquivos válidos continuam sendo emitidos em `stdout`.

Uma pasta sem WAV gera zero linhas e termina com sucesso. Falha ao enumerar a pasta interrompe a operação.

## Códigos de saída

| Código | Significado |
| --- | --- |
| `0` | Todos os arquivos encontrados foram inspecionados ou nenhum WAV foi encontrado |
| `1` | Um arquivo é inválido ou ocorreu erro de leitura/varredura |
| `2` | Uso incorreto ou o caminho de `scan` não é uma pasta |

## Saída JSON Lines

Cada linha representa um arquivo válido e contém `file`, `channels`, `sample_rate_hz`, `bit_depth`, `frames` e `duration_seconds`. Os nomes e a ordenação são estáveis para uma mesma árvore de diretórios, mas nomes de pasta ainda podem revelar locais. Não trate o caminho como identificador anonimizado.

O contrato atual não tem número de versão no objeto. Antes de adicionar, remover ou renomear campos, introduza uma versão de esquema documentada e uma estratégia de compatibilidade.
