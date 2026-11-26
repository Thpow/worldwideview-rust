# CC Tracts Clip

WorldWideView Rust data-source package for `arcgis.71de06a0bb30.l0`.

ArcGIS FeatureServer layer 'CC_Tracts_Clip' from 'CC_Tracts_Clip'. This layer contains census tract boundaries clipped to the boundary of Commerce City. It includes supplemental data from the American Community Survey (ACS) for selected economic, demographic, and housing occupancy metrics used to evaluate displacement risk. This layer was developed by Matrix Design Group from April-September 2025 as part of Commer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71de06a0bb304b8887cf363c9db647b7
- Service: https://services.arcgis.com/pgpW6qJ4VMq85bSI/arcgis/rest/services/CC_Tracts_Clip/FeatureServer
- Layer: `CC_Tracts_Clip` (`esriGeometryPolygon`)
- Owner: `MatrixGeneral`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
