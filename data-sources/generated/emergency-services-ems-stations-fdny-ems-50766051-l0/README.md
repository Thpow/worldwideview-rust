# Emergency Services — EMS Stations (FDNY-EMS)

WorldWideView Rust data-source package for `arcgis.5076605145de.l0`.

ArcGIS FeatureServer layer 'EMS Stations (FDNY-EMS)' from 'Emergency_Services'. Geographic representation of Emergency Services in NYC. Including police stations, EMS stations, and fire stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5076605145de4ef893e9b4ecf79847d2
- Service: https://services1.arcgis.com/8cuieNI8NbqQZQVJ/arcgis/rest/services/Emergency_Services/FeatureServer
- Layer: `EMS Stations (FDNY-EMS)` (`esriGeometryPoint`)
- Owner: `nycem_adminpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
