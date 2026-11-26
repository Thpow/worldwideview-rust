# BRFSS substanceuse

WorldWideView Rust data-source package for `arcgis.943ac7ced60d.l0`.

ArcGIS FeatureServer layer 'BRFSS_2011_2015_smoking' from 'BRFSS_substanceuse'. Substance use KY BRFS data fro NKHD regions

- ArcGIS item: https://www.arcgis.com/home/item.html?id=943ac7ced60d47d19b6ee893e60796e3
- Service: https://services6.arcgis.com/yFolGKfONX3jIhpY/arcgis/rest/services/BRFSS_substanceuse/FeatureServer
- Layer: `BRFSS_2011_2015_smoking` (`esriGeometryPolygon`)
- Owner: `NKHDmapper`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
