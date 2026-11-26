# MH370 Flight Path — ACARS Point Project

WorldWideView Rust data-source package for `arcgis.86a1b6e71af7.l0`.

ArcGIS FeatureServer layer 'ACARS_Point_Project' from 'MH370_Flight_Path'. MH370 Flight Path

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86a1b6e71af74979ba38095543d48f07
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/MH370_Flight_Path/FeatureServer
- Layer: `ACARS_Point_Project` (`esriGeometryPoint`)
- Owner: `bflanagan_bureau`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
