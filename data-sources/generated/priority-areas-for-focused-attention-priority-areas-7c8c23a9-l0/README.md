# Priority Areas for Focused Attention — Priority Areas

WorldWideView Rust data-source package for `arcgis.7c8c23a92759.l0`.

ArcGIS FeatureServer layer 'Priority Areas' from 'Priority Areas for Focused Attention'. The Priority Area for Focused Attention represent 3.8 million acres of forested land in Montana in which there are significant forest health issues or wildfire risk.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c8c23a927594112bbb69c4d4a999ffb
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/Tier2_PriorityAreas/FeatureServer
- Layer: `Priority Areas` (`esriGeometryPolygon`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
