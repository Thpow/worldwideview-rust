# Seattle Streets: Seattle Streets

WorldWideView Rust data-source package for `arcgis.f91318f1cc43.l0`.

ArcGIS FeatureServer layer 'Seattle Streets' from 'Seattle Streets'. SDOT maintained data about streets in Seattle. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f91318f1cc43489fb0e7aca2fde22899
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Seattle_Streets_1/FeatureServer
- Layer: `Seattle Streets` (`esriGeometryPolyline`)
- Owner: `Transportation_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
