# Open Street Map - Points of interest — Punten

WorldWideView Rust data-source package for `arcgis.90830abcc0a5.l0`.

ArcGIS FeatureServer layer 'Punten' from 'OpenStreetMap - Points of interest'. Dit item bevat interessante locaties uit OpenStreetMap die te maken hebben met points of interest. Denk onder andere aan bank, bibliotheek, bioscoop, gemeentehuis, kantoor, kerk, museum, postkantoor, school, theater, universiteit en zwembad.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90830abcc0a54b04a968c451e4122341
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/OSM_POI/FeatureServer
- Layer: `Punten` (`esriGeometryPoint`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
