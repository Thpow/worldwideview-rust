# AUB Airport AOI

WorldWideView Rust data-source package for `arcgis.1e70dd6f8851.l0`.

ArcGIS FeatureServer layer 'sde.DBO.AUB_Airport_AOI' from 'AirportAOI'. Lewiston-Auburn Airport area of influence

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e70dd6f88514edbad74ed2c62bec5f8
- Service: https://services1.arcgis.com/4nU7cbKqLfftauX2/arcgis/rest/services/AirportAOI/FeatureServer
- Layer: `sde.DBO.AUB_Airport_AOI` (`esriGeometryPolygon`)
- Owner: `AccessAuburnAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
