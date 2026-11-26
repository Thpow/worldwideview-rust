# EconomiaMar — Governação e Outras Entidades

WorldWideView Rust data-source package for `arcgis.284e024e818e.l0`.

ArcGIS FeatureServer layer 'Governação e Outras Entidades' from 'EconomiaMar'. O mapa dos Setores Estratégicos - "Economia do Mar" - disponibiliza informação de diversos atores estratégicos que atuam na cidade e na região.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=284e024e818e47d590ddd6365c1768cf
- Service: https://services.arcgis.com/1dSrzEWVQn5kHHyK/arcgis/rest/services/EconomiaMar/FeatureServer
- Layer: `Governação e Outras Entidades` (`esriGeometryPoint`)
- Owner: `geodados_CML`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
