# Tsunami Inundation Zone (SD County) — Tsunami Hazard Area 2022

WorldWideView Rust data-source package for `arcgis.cfbd6a1ec5a0.l0`.

ArcGIS FeatureServer layer 'Tsunami_Hazard_Area_2022' from 'Tsunami Inundation Zone (SD County)'. 2022 Tsunami Hazard Area queried to only display: Evacuate = 'Yes, Tsunami Hazard Area'

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfbd6a1ec5a045c2bbb299d7fff4de45
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/TsunamiFS/FeatureServer
- Layer: `Tsunami_Hazard_Area_2022` (`esriGeometryPolygon`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
