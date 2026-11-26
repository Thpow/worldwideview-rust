# Oregon U.S. Drought Monitor

WorldWideView Rust data-source package for `arcgis.13e6367dc902.l0`.

ArcGIS FeatureServer layer 'Oregon U.S. Drought Monitor' from 'Oregon U.S. Drought Monitor'. Current U.S. Drought Monitor polygons clipped to Oregon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13e6367dc90246cd80b98c982bb84df5
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/Oregon_US_Drought_Monitor/FeatureServer
- Layer: `Oregon U.S. Drought Monitor` (`esriGeometryPolygon`)
- Owner: `chandral_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
