# Digital Gateway Property Owner Interest Applications

WorldWideView Rust data-source package for `arcgis.307c7effb488.l0`.

ArcGIS FeatureServer layer 'DigitalGateway_Applications_20211221' from 'Digital Gateway Property Owner Interest Applications'. This layer is intended to be used primarily for data analysis and cartographic overlay. This layer is used by multiple Prince William County applications such as County Mapper, Demographic Mapper, GPIN Centered Maps, and internal mapping projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=307c7effb4884f3f8d02151661387797
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/DigitalGateway_Applications_20211221/FeatureServer
- Layer: `DigitalGateway_Applications_20211221` (`esriGeometryPolygon`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
