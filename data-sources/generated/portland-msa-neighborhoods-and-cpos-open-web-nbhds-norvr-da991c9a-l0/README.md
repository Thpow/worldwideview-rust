# Portland MSA Neighborhoods and CPOs - OPEN — Web nbhds norvr

WorldWideView Rust data-source package for `arcgis.da991c9a531d.l0`.

ArcGIS FeatureServer layer 'Web_nbhds_norvr' from 'Portland MSA Neighborhoods and CPOs - OPEN'. Collected geographic boundaries (w/ major rivers removed for web map use) for most of the existing neighborhoods & CPOs in the Portland Metropolitan Statistical Area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da991c9a531d48e7b0e0aa501661b9be
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/Web_Neighborhoods_Apr17/FeatureServer
- Layer: `Web_nbhds_norvr` (`esriGeometryPolygon`)
- Owner: `rmorris_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
