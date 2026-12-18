# Privacidade e dados de campo

Gravações ambientais podem conter vozes, coordenadas, espécies ameaçadas e nomes internos de locais. Trate mídia e metadados como dados potencialmente sensíveis.

## O que Ecoa faz

- Processa arquivos localmente; não tem cliente HTTP, telemetria ou serviço remoto.
- Lê cabeçalhos e metadados técnicos mínimos do contêiner; não decodifica amostras.
- Em `inspect`, imprime apenas o nome do arquivo; em `scan`, imprime o caminho relativo à pasta selecionada.
- Em diagnósticos, evita imprimir o caminho absoluto e o conteúdo do áudio.
- Não grava nem modifica arquivos de origem.

## O que Ecoa não faz

- Não inspeciona todos os chunks de metadados e não detecta coordenadas embutidas.
- Não remove metadados, vozes, identificadores, dados de localização ou informação de espécie.
- Não avalia risco de conservação, base legal ou autorização para publicar gravações.
- Não torna anônimo um conjunto de dados.

Antes de publicar manifestos ou logs, revise nomes relativos de arquivo e pasta. Não adicione gravações reais, coordenadas, nomes de propriedades ou locais sensíveis a issues, pull requests ou testes.

## Limites operacionais

O parser valida estrutura, não origem ou intenção do arquivo. Varreduras em árvores muito grandes mantêm a lista de caminhos em memória. Use apenas diretórios que você tem autorização para ler e mantenha os dados originais nos ambientes aprovados pelo projeto de pesquisa.
