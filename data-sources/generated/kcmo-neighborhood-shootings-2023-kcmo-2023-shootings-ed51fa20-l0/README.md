# KCMO Neighborhood Shootings 2023 — KCMO 2023 shootings

WorldWideView Rust data-source package for `arcgis.ed51fa20fc1e.l0`.

ArcGIS FeatureServer layer 'KCMO_2023_shootings' from 'KCMO_Neighborhood_Shootings_2023'. Shooting counts per KCMO Neighborhoods for all of 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed51fa20fc1e49669d92259b732570bb
- Service: https://services3.arcgis.com/4LOAHoFXfea6Y3Et/arcgis/rest/services/KCMO_Neighborhood_Shootings_2023/FeatureServer
- Layer: `KCMO_2023_shootings` (`esriGeometryPolygon`)
- Owner: `UJCho@JACKSONGOV.ORG_jacksoncomo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
