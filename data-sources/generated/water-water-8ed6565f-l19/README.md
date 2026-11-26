# Water

WorldWideView Rust data-source package for `arcgis.8ed6565f93a0.l19`.

ArcGIS FeatureServer layer 'Water' from 'Water'. This dataset represents the bodies of water in Baltimore City.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ed6565f93a04455ae6bd5bcb7d272db
- Service: https://services1.arcgis.com/UWYHeuuJISiGmgXx/arcgis/rest/services/Water/FeatureServer
- Layer: `Water` (`esriGeometryPolygon`)
- Owner: `baltimore_city`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
