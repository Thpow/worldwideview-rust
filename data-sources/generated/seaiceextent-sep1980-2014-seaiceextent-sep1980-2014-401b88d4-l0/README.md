# Sea Ice Extent Sep1980 2014 (p.desalvo geoss)

WorldWideView Rust data-source package for `arcgis.401b88d402a3.l0`.

ArcGIS FeatureServer layer 'SeaIceExtent_Sep1980_2014' from 'SeaIceExtent_Sep1980_2014'. Sea ice extent, from 1980 to 2014 (five-year intervals).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=401b88d402a34d3fbfefc8da733c1401
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/SeaIceExtent_Sep1980_2014/FeatureServer
- Layer: `SeaIceExtent_Sep1980_2014` (`esriGeometryPolygon`)
- Owner: `p.desalvo_geoss`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
