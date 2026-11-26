# Aviation Facilities (USDOT BTS)

WorldWideView Rust data-source package for `arcgis.1551114f78e3.l0`.

ArcGIS FeatureServer layer 'Aviation Facilities' from 'Aviation Facilities'. The dataset provides users with information about airport locations and attributes and can be used for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1551114f78e34d8395fd77bf41cd8a80
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Aviation_Facilities/FeatureServer
- Layer: `Aviation Facilities` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
