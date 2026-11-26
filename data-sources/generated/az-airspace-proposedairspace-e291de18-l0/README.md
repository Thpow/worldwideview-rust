# AZ Airspace — Proposed Airspace

WorldWideView Rust data-source package for `arcgis.e291de180b99.l0`.

ArcGIS FeatureServer layer 'ProposedAirspace' from 'AZ Airspace'. Airspaces included in the Proposed Action 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e291de180b99476ab451baeb00fbf8c8
- Service: https://services.arcgis.com/wgcHnVlNZ7zk98J7/arcgis/rest/services/AZ_Airspace/FeatureServer
- Layer: `ProposedAirspace` (`esriGeometryPolygon`)
- Owner: `christine.chaplinGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
