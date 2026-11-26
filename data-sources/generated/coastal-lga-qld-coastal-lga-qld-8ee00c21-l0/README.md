# Coastal LGA QLD

WorldWideView Rust data-source package for `arcgis.8ee00c2161f8.l0`.

ArcGIS FeatureServer layer 'Coastal_LGA_QLD' from 'Coastal_LGA_QLD'. Queensland Local Government Area Boundaries which contain QFES tsunami evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ee00c2161f847238eea7d3c240ccaa0
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Coastal_LGA_QLD/FeatureServer
- Layer: `Coastal_LGA_QLD` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
