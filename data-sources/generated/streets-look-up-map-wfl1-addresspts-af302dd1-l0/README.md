# Streets Look Up Map — AddressPts

WorldWideView Rust data-source package for `arcgis.af302dd10bdc.l0`.

ArcGIS FeatureServer layer 'AddressPts' from 'Streets Look Up Map_WFL1'. Determine public vs. private right-of-ways

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af302dd10bdc4a858cc255e19aabb522
- Service: https://services1.arcgis.com/TBWWZRJoZeMDaqgb/arcgis/rest/services/Streets_Look_Up_Map_WFL1/FeatureServer
- Layer: `AddressPts` (`esriGeometryPoint`)
- Owner: `TOP.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
