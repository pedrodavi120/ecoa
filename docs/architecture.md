# Arquitetura

## C4 — contexto

```mermaid
flowchart LR
    researcher[Pesquisador ou curador] -->|arquivo local| ecoa[Ecoa CLI]
    ecoa -->|metadados JSONL| pipeline[Pipeline local de pesquisa]
```

Ecoa não se conecta a serviços, bancos ou classificadores. Áudio e caminhos permanecem na máquina do usuário.

## C4 — contêineres

O projeto é um único executável, sem serviço ou banco de dados.

```mermaid
flowchart TB
    user[Usuário]
    subgraph local[Máquina local]
      cli[ecoa: parser de argumentos, descoberta, JSONL]
      lib[Biblioteca Rust: parser RIFF/WAVE e tipos]
      files[(Arquivos WAV)]
      stdout[stdout: JSON Lines]
      stderr[stderr: diagnósticos]
    end
    user --> cli
    cli --> files
    cli --> lib
    lib --> cli
    cli --> stdout
    cli --> stderr
```

## C4 — componentes

```mermaid
flowchart LR
    args[Argumentos CLI] --> dispatch[Despacho inspect / scan]
    dispatch --> discover[Descoberta ordenada]
    dispatch --> inspect[inspect_wav]
    discover --> inspect
    inspect --> reader[Leitor de cabeçalhos RIFF]
    reader --> validation[Validação de chunks e PCM]
    validation --> metadata[Metadados tipados]
    metadata --> json[Serializador JSONL]
    validation --> errors[Erros tipados]
    errors --> stderr[Diagnósticos]
```

O caminho principal fica em `src/lib.rs`; `src/main.rs` cuida da interface de linha de comando, descoberta de arquivos, serialização de saída e códigos de processo.

## Fluxo atual

1. `inspect_wav` abre o arquivo e valida a assinatura RIFF/WAVE e o tamanho declarado.
2. O leitor percorre somente cabeçalhos de chunks, valida o `fmt ` e localiza `data`.
3. A duração é derivada de `data_bytes / block_align / sample_rate`.
4. O CLI serializa somente metadados e o nome relativo do arquivo.

O payload de áudio não é lido. O parser usa memória constante por arquivo, além dos cabeçalhos e contadores. `scan` coleta os caminhos encontrados e os ordena antes da leitura: usa O(n) memória e O(n log n) tempo para ordenação. Isso é simples e determinístico, mas não é adequado a diretórios com milhões de arquivos; processamento em lotes fica para uma necessidade demonstrada.

## Invariantes

- Todo offset e tamanho de chunk é limitado pelo tamanho RIFF e pelo tamanho real do arquivo.
- Um arquivo precisa ter exatamente um chunk `fmt ` e um `data`; duplicatas são ambíguas e rejeitadas.
- O formato precisa declarar PCM inteiro (`format code 1`), profundidade aceita e relações coerentes entre canais, byte rate e block alignment.
- Nenhuma amostra, interpretação ecológica ou coordenada é escrita pelo programa.
- A ordem da saída de `scan` é determinística para a mesma árvore de diretórios.
- Erros não carregam conteúdo de áudio; caminhos mostrados são limitados ao nome ou à raiz relativa.

## Estratégia de testes

Os testes criam bytes WAV mínimos na memória. Eles cobrem metadados PCM válidos, encoding não suportado, quadros incompletos e casos de fronteira do parser. Não são necessários arquivos reais nem fixtures binárias no Git.

## Próximas fronteiras

Catálogos e metadados de pesquisa devem ficar separados do parser do contêiner. O contrato CLI só deve mudar junto com uma versão de esquema documentada. A leitura de GUANO/BWF e a remoção de geolocalização precisam de RFC/ADR próprio, fixtures sintéticas de teste e uma política que evite publicar coordenadas por padrão.
