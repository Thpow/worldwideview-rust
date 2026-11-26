# EPA Utah Cities

WorldWideView Rust data-source package for `arcgis.80e125ade781.l0`.

ArcGIS FeatureServer layer 'EPA_Utah_Cities' from 'EPA_Utah_Cities'. These data were first created through a cooperative effort of the Governor's Office of Planning and Budget, the Utah Department of Transportation, the Utah State Tax Commission, and AGRC. All incorporated municipalities in the state through dates varying from 1984 to 1992 were initially represented. Updates for further annexations and disconnection

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80e125ade78147d88b083aeb637a2cd5
- Service: https://services1.arcgis.com/WTeo28TIuKuIFAJu/arcgis/rest/services/EPA_Utah_Cities/FeatureServer
- Layer: `EPA_Utah_Cities` (`esriGeometryPolygon`)
- Owner: `eleydsman11`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
