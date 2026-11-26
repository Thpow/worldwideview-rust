# Cell Towers — Carteret GIS.Carteret.Cellular towers

WorldWideView Rust data-source package for `arcgis.ca28cbb9a6af.l0`.

ArcGIS FeatureServer layer 'CarteretGIS.CARTERET.Cellular_towers' from 'Cell Towers'. This dataset represents federally regulated cellular towers in Carteret County, NC. The FAA Case Number, Registration Number, Status and elevation/height is reported including links to the Federal Communications Commission webpage for each cellular tower.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca28cbb9a6af4d30a3edb171913e6cef
- Service: https://arcgisweb.carteretcountync.gov/arcgis/rest/services/Layers/Cell_Towers/FeatureServer
- Layer: `CarteretGIS.CARTERET.Cellular_towers` (`esriGeometryPoint`)
- Owner: `maureend`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
