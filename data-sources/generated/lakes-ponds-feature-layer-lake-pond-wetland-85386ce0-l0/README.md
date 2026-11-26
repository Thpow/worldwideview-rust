# Lakes & Ponds Feature Layer: Lake, Pond, Wetland

WorldWideView Rust data-source package for `arcgis.85386ce03385.l0`.

ArcGIS FeatureServer layer 'Lake, Pond, Wetland' from 'Lakes & Ponds Feature Layer'. Lakes, Ponds & Wetlands within The Woodlands and surrounding areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85386ce033854d29811becd052daa0bf
- Service: https://tharcgis2.thewoodlands-tx.gov/arcgis/rest/services/LAKES/FeatureServer
- Layer: `Lake, Pond, Wetland` (`esriGeometryPolygon`)
- Owner: `WoodlandsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
