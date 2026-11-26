# Hospitals: Hospitals

WorldWideView Rust data-source package for `arcgis.160661da11d2.l2`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals'. NB hospitals containing data about total and occupied beds in hospital, and ICU.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=160661da11d24b55903f4761e35553a4
- Service: https://services5.arcgis.com/WO0dQcVbxj7TZHkH/arcgis/rest/services/Hospitals/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `GeoOps_DPSNB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
