# Development Tracking Dashboard Map — Building Permits

WorldWideView Rust data-source package for `arcgis.ab42430fff44.l0`.

ArcGIS FeatureServer layer 'BuildingPermits' from 'Development_Tracking_Dashboard_Map'. To be used for the Development Tracking Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab42430fff4444068bcf1432bfc144fe
- Service: https://services.arcgis.com/q3mIlR87lZlZsds3/arcgis/rest/services/Development_Tracking_Dashboard_Map/FeatureServer
- Layer: `BuildingPermits` (`esriGeometryPoint`)
- Owner: `julie.pajuluoma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
