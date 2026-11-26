# Railroad Crossings — Rail Crossings

WorldWideView Rust data-source package for `arcgis.d274f3fb89fd.l0`.

ArcGIS FeatureServer layer 'Rail Crossings' from 'Railroad_Crossings'. The purpose of this data set is to inventory all railroad crossings in the State of Oklahoma.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d274f3fb89fd463d886be03d8cc3716e
- Service: https://services6.arcgis.com/RBtoEUQ2lmN0K3GY/arcgis/rest/services/Railroad_Crossings/FeatureServer
- Layer: `Rail Crossings` (`esriGeometryPoint`)
- Owner: `OKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
