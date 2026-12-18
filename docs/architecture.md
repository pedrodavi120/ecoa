# Arquitetura

## Fluxo

```mermaid
flowchart LR
    Researcher[Pesquisador] --> CLI[CLI Ecoa]
    Folder[Pasta ou lista de arquivos] --> CLI
    CLI --> Parser[Parser RIFF/WAVE]
    Parser --> Stream[Leitura PCM por quadro]
    Stream --> Findings[Achados estruturais e PCM constante]
    Findings --> Text[Texto ou JSONL]
```

O processo é local e somente de leitura. A CLI resolve a entrada e controla ordenação; o parser valida o contêiner; o verificador de sinal percorre os bytes PCM sem decodificá-los; o renderizador produz uma linha por arquivo.

## Invariantes

- A validação de limites RIFF e chunks precede qualquer leitura do payload.
- O tamanho de cada quadro é limitado pelo campo `block_align` de 16 bits, então o uso extra de memória do detector é O(tamanho do quadro), independente da duração do áudio.
- O arquivo nunca é alterado, copiado, enviado ou apagado.
- `PCM_CONSTANT` é aviso porque não distingue captura parada de silêncio válido.
- Arquivos individuais com erro não encerram uma auditoria em lote; erro ao enumerar uma pasta ou ler a lista é fatal.
- Links simbólicos não são seguidos durante a recursão.

## Análise de complexidade

Para cada gravação a auditoria faz leitura sequencial do contêiner e do trecho de áudio necessário à checagem. O tempo é O(tamanho do arquivo). O detector para ao encontrar um quadro diferente do primeiro. O uso de memória não cresce com o arquivo; a CLI mantém a lista de caminhos encontrados em memória (O(número de arquivos) para pastas/listas).

## Limites

Não há parser de metadados BWF/GUANO, cálculo de métricas acústicas, classificação nem correção de áudio. O contrato da CLI é 0.x e não possui versão de esquema no JSONL. Alterações de saída precisam ser registradas no changelog e acompanhadas de compatibilidade antes de 1.0.
