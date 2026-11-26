# IncentiveZones: Incentive Zones

WorldWideView Rust data-source package for `arcgis.3175d7aa4a2b.l0`.

ArcGIS FeatureServer layer 'Incentive Zones' from 'IncentiveZones'. Areas where cash or "near-cash" incentives are provided to attract or retain businesses; or to increase property value in the area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3175d7aa4a2b45e894a8661057140157
- Service: https://services.arcgis.com/l0M0OC6J9QAHCiGx/arcgis/rest/services/IncentiveZones/FeatureServer
- Layer: `Incentive Zones` (`esriGeometryPolygon`)
- Owner: `eowyn14`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
