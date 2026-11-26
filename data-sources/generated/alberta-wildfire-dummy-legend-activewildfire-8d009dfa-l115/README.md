# Alberta Wildfire Dummy Legend — Active Wildfire

WorldWideView Rust data-source package for `arcgis.8d009dfafa01.l115`.

ArcGIS FeatureServer layer 'ActiveWildfire' from 'Alberta Wildfire Dummy Legend'. The data contained within this service was created to support the Alberta Wildfire Legend, as seen in the Alberta Wildfire Status web experience. This data does not represent actual wildfire activity and should not be used for wildfire mapping purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d009dfafa014ecbb511d3c564ec93a9
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/Alberta_Wildfire_Dummy_Legend/FeatureServer
- Layer: `ActiveWildfire` (`esriGeometryPoint`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
