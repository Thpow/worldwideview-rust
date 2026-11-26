# TylerEPL — Address Points

WorldWideView Rust data-source package for `arcgis.2eeb890c3536.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'TylerEPL'. Feature service (test) to support Tyler EPL deployment

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2eeb890c353645ed9f4a5e5a6fa467fe
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/TylerEPL/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `CityofSaintPaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
