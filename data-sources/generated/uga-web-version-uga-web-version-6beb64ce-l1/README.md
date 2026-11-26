# UGA - web version

WorldWideView Rust data-source package for `arcgis.6beb64ce0b38.l1`.

ArcGIS FeatureServer layer 'UGA -web version' from 'UGA - web version'. Urban growth areas in Clallam County (cities incorporated & unincorporated). Excludes coverage of Port Angeles Harbor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6beb64ce0b384e0bba464d0a1674474f
- Service: https://services8.arcgis.com/noCZ2SM2C0rVag8y/arcgis/rest/services/Urban_Growth_Area/FeatureServer
- Layer: `UGA -web version` (`esriGeometryPolygon`)
- Owner: `webdownloads`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
