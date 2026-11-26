# WDPA UGA Protected Areas

WorldWideView Rust data-source package for `arcgis.1342e9724245.l0`.

ArcGIS FeatureServer layer 'WDPA_UGA_Protected_Areas' from 'WDPA UGA Protected Areas_WFL1'. ganda has a Total 711Protected Areas of which 37 are with management effectiveness evaluations (i.e., Terrestrial and Inland Waters Protected Areas, Marine Protected Areas and Other effective area-based conservation measures)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1342e97242454f01b436dd1092043276
- Service: https://services8.arcgis.com/oTalEaSXAuyNT7xf/arcgis/rest/services/WDPA_UGA_Protected_Areas_WFL1/FeatureServer
- Layer: `WDPA_UGA_Protected_Areas` (`esriGeometryPolygon`)
- Owner: `e_thomas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
