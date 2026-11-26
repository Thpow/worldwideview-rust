# US_Counties_Pop: US_Counties_Pop

WorldWideView Rust data-source package for `arcgis.7aec905c2599.l0`.

ArcGIS FeatureServer layer 'US_Counties_Pop' from 'US_Counties_Pop'. US counties polygon with population field & fields identifying Illinois and neighboring counties

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7aec905c2599480fba52e82ce23353e2
- Service: https://services1.arcgis.com/Ggva1SWphWGX4bb8/arcgis/rest/services/US_Counties_Pop/FeatureServer
- Layer: `US_Counties_Pop` (`esriGeometryPolygon`)
- Owner: `wiuhighwayman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
