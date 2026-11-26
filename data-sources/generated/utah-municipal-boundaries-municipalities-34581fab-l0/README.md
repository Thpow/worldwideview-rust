# Utah Municipal Boundaries — Municipalities

WorldWideView Rust data-source package for `arcgis.34581fab5747.l0`.

ArcGIS FeatureServer layer 'Municipalities' from 'Utah Municipal Boundaries'. These data were first created through a cooperative effort of the Governor's Office of Planning and Budget, the Utah Department of Transportation, the Utah State Tax Commission, and UGRC. All incorporated municipalities in the state through dates varying from 1984 to 1992 were initially represented. Updates for further annexations and disconnection

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34581fab57474a3f89fd19a2204c32cc
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/ArcGIS/rest/services/UtahMunicipalBoundaries/FeatureServer
- Layer: `Municipalities` (`esriGeometryPolygon`)
- Owner: `SCGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
