# Roadmap

O roadmap prioriza passos verificáveis antes de análise ecológica. Uma entrega só entra quando resolve um fluxo real, tem contrato documentado e não transforma saída de modelo em observação confirmada.

## 0.1 — Inspeção local

- [x] Validar limites de RIFF/WAVE e chunks PCM.
- [x] Inspecionar arquivo ou varrer pasta recursivamente.
- [x] Emitir JSON Lines determinístico sem copiar amostras.
- [x] Cobrir parser e CLI com CI.
- [ ] Publicar a primeira tag após revisão humana e autenticação do repositório.

## 0.2 — Inventário de campo seguro

- [ ] Definir um manifesto de inventário versionado e determinístico.
- [ ] Avaliar leitura seletiva de GUANO/BWF com campos de localização omitidos por padrão.
- [ ] Documentar interoperabilidade com um fluxo de pesquisa bioacústica existente.
- [ ] Medir tempo e memória em uma coleção não sensível e reproduzível.

## 0.3 — Entradas reproduzíveis para análise

- [ ] Adicionar adaptadores lossless atrás de uma fronteira interna estável.
- [ ] Adicionar segmentação configurável sem alterar a mídia de origem.
- [ ] Registrar versões da ferramenta e dos adaptadores nos manifestos.

Identificação de espécies, índices acústicos e conclusões sobre biodiversidade ficam fora até haver método de referência, protocolo de avaliação reproduzível e dados adequados licenciados para teste.
