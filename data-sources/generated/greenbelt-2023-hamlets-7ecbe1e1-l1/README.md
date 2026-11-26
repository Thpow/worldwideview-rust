# Greenbelt 2023 — Hamlets

WorldWideView Rust data-source package for `arcgis.7ecbe1e14e67.l1`.

ArcGIS FeatureServer layer 'Hamlets' from 'Greenbelt_2023'. This map contains the existing land use designations of the Greenbelt Plan / Cette carte indique les désignations d’utilisation du territoire actuelles du Plan de la ceinture de verdure

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ecbe1e14e674ab3a219890f912f0852
- Service: https://services8.arcgis.com/an2qUXEibSb0SX1R/arcgis/rest/services/Greenbelt_2023/FeatureServer
- Layer: `Hamlets` (`esriGeometryPoint`)
- Owner: `mahgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
