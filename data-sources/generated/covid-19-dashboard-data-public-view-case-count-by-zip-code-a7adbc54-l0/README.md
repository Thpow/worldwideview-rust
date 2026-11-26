# COVID-19 Dashboard Data Public VIEW — Case Count by Zip Code

WorldWideView Rust data-source package for `arcgis.a7adbc54e692.l0`.

ArcGIS FeatureServer layer 'Case Count by Zip Code' from 'COVID-19 Dashboard Data PUBLIC VIEW'. This data supports the Emergency Operation Center COVID-19. It displays demographic, zip, and jurisdiction statistics and is used in the COVID-19 dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7adbc54e6924dbc98489136497a58b8
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Covid19_San_Diego_County_Statistics_PUBLIC_VIEW/FeatureServer
- Layer: `Case Count by Zip Code` (`esriGeometryPoint`)
- Owner: `cosd.hhsa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
