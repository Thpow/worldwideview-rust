# POI Transportes — Estações de Comboio

WorldWideView Rust data-source package for `arcgis.ea654070f91a.l0`.

ArcGIS FeatureServer layer 'Estações de Comboio' from 'POITransportes'. Serviço de mapa relativo às principais estações de transportes, interfaces fluviais, elevadores e ascensores, postos de carregamento Mobi E e zonas de emissões reduzidas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea654070f91a4e4da6531fff0e2614a2
- Service: https://services.arcgis.com/1dSrzEWVQn5kHHyK/arcgis/rest/services/POITransportes/FeatureServer
- Layer: `Estações de Comboio` (`esriGeometryPoint`)
- Owner: `geodados_CML`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
