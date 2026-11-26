# Final Vectors — SouthCoast Offshore

WorldWideView Rust data-source package for `arcgis.c83ed9187479.l0`.

ArcGIS FeatureServer layer 'SouthCoast_Offshore' from 'FinalVectors'. Suitability model for oyster farming in South Coast, MA. Includes bathymetry, eelgrass buffer of 25ft, hard substrate, Shellfish Management Areas, and vessel traffic. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c83ed91874794d8185937d986170e6b4
- Service: https://services1.arcgis.com/KUeKSLlMUcWvuPRM/arcgis/rest/services/FinalVectors/FeatureServer
- Layer: `SouthCoast_Offshore` (`esriGeometryPolygon`)
- Owner: `watermulder.s_MSP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
