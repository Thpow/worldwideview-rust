# Digital Gateway Applications

WorldWideView Rust data-source package for `arcgis.94adde3c1f9e.l0`.

ArcGIS FeatureServer layer 'DigitalGateway_Applications_v2' from 'Digital Gateway Applications v2'. This layer represents the applications received for inclusion in the Pageland Road area as part of or an addition to the Data Center Opportunity Zone Overlay District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94adde3c1f9e48788e9b1382937be85c
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/DigitalGateway_Applications_v2/FeatureServer
- Layer: `DigitalGateway_Applications_v2` (`esriGeometryPolygon`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
