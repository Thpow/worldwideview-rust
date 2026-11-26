# Monitors: Air Monitors

WorldWideView Rust data-source package for `arcgis.878d490e2c68.l0`.

ArcGIS FeatureServer layer 'Air Monitors' from 'Monitors'. Air quality monitor locations in Arizona. The intention with which the data set was developed is for general reference only. It is representative only presenting a single point in time for air quality monitor locations. It is not the final or authoritative legal documentation for air quality monitor locations located in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=878d490e2c684f45adec8cbddeb3b882
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/Monitors/FeatureServer
- Layer: `Air Monitors` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
