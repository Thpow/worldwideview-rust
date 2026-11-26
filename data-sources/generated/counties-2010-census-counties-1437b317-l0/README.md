# Counties: 2010_Census Counties

WorldWideView Rust data-source package for `arcgis.1437b317240c.l0`.

ArcGIS FeatureServer layer '2010_Census Counties' from 'Counties'. This is the map for the 254 counties for Texas State.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1437b317240c494aa9090c8866a793d0
- Service: https://services2.arcgis.com/5MVN2jsqIrNZD4tP/arcgis/rest/services/Counties2019/FeatureServer
- Layer: `2010_Census Counties` (`esriGeometryPolygon`)
- Owner: `suhan.li_TEA_Texas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
