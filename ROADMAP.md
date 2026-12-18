# Roadmap

O roadmap prioriza passos verificáveis antes de análise ecológica. Uma entrega só entra quando resolve um fluxo real, tem contrato documentado e não transforma saída de modelo em observação confirmada.

## 0.1 — Pré-voo ecoacústico local

- [x] Validar limites de RIFF/WAVE e chunks PCM.
- [x] Auditar arquivo, pasta ou lista explícita por `stdin`.
- [x] Detectar arquivo vazio e blocos PCM byte a byte constantes.
- [x] Emitir texto legível e JSON Lines para CI.
- [x] Cobrir parser e CLI com CI.
- [ ] Publicar a primeira tag após revisão humana e autenticação do repositório.

## 0.2 — Validação com fluxos de pesquisa

- [ ] Validar códigos, falsos positivos e formatos com pesquisadores ecoacústicos.
- [ ] Confirmar fluxo de listas/manifests e contrato JSONL com integradores.
- [ ] Medir tempo e memória em conjunto não sensível e reproduzível.
- [ ] Avaliar validações adicionais apenas quando houver evidência de necessidade.

## Fora do escopo atual

Classificação, índices acústicos, transcodificação e conclusões sobre biodiversidade exigem outro problema, método de referência, validação reproduzível e dados apropriados. Não serão adicionados por conveniência ao pré-voo.

Identificação de espécies, índices acústicos e conclusões sobre biodiversidade ficam fora até haver método de referência, protocolo de avaliação reproduzível e dados adequados licenciados para teste.
