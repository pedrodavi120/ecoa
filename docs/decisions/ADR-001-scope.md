# ADR-001: Começar por inspeção local de metadados acústicos

- **Status:** Aceita
- **Data:** 2026-12-18

## Contexto

Gravações de monitoramento ambiental são grandes e podem carregar informação privada ou de conservação. Um pipeline que começa por classificar sons aumenta dependências, risco de falsas conclusões e custo de validação científica. O primeiro passo útil deve ser menor, reproduzível e verificável sem transferir o arquivo.

## Decisão

Começar com uma CLI local em Rust que valida um subconjunto explícito de RIFF/WAVE PCM e emite metadados em JSON Lines. Não decodificar amostras, inferir espécies ou enviar arquivos na primeira versão.

## Alternativas consideradas

### Usar uma biblioteca de WAV de terceiros

- **Vantagem:** menos código de parser e suporte mais amplo.
- **Desvantagem:** adiciona dependência/runtime e pode aceitar formatos fora do contrato estreito documentado.
- **Decisão:** manter parser próprio pequeno apenas para inspeção dos campos necessários; expandir formato somente com testes e referência clara.

### Começar com classificador de espécies

- **Vantagem:** demonstração visual imediata.
- **Desvantagem:** resultados dependem do modelo, conjunto de referência, ambiente de gravação e avaliação; rótulos podem ser confundidos com observações verificadas.
- **Decisão:** fora do escopo inicial.

### Subir áudio para processamento remoto

- **Vantagem:** facilita processamento distribuído.
- **Desvantagem:** transfere mídia sensível e introduz conta, custo, disponibilidade e governança de dados.
- **Decisão:** fora do escopo inicial; nenhum cliente de rede é adicionado.

## Consequências

- O primeiro release é deliberadamente menor que uma estação de trabalho de bioacústica.
- O contrato é fácil de testar sem gravações reais, mas o parser não cobre todos os WAV válidos.
- A diferenciação de produto precisa evoluir para inventário, proveniência e privacidade de metadados; o parser sozinho não é diferencial suficiente.
- Suporte a GUANO/BWF, redaction, segmentação ou classificadores exige decisão própria, avaliação e documentação de falsos resultados.
