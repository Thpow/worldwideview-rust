# ElementarySchoolZone: ElementarySchoolZone

WorldWideView Rust data-source package for `arcgis.0147264f69ba.l0`.

ArcGIS FeatureServer layer 'ElementarySchoolZone' from 'ElementarySchoolZone'. The Elementary School Zone layer contains enrollment areas for Sarasota County public elementary schools.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0147264f69ba4e3391baf415dd5c1cfb
- Service: https://ags3.scgov.net/server/rest/services/Hosted/ElementarySchoolZone/FeatureServer
- Layer: `ElementarySchoolZone` (`esriGeometryPolygon`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
