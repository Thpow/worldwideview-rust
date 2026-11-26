# School Locator — Educational Facilities

WorldWideView Rust data-source package for `arcgis.b4046dcc0e7a.l0`.

ArcGIS FeatureServer layer 'Educational Facilities' from 'SchoolLocator'. School attendance zones and related educational facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4046dcc0e7a4a638346383c8343445a
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/SchoolLocator/FeatureServer
- Layer: `Educational Facilities` (`esriGeometryPoint`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
