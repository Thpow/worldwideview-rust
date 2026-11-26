# Heart Disease Hospitalizations

WorldWideView Rust data-source package for `arcgis.7064152ebe31.l0`.

ArcGIS FeatureServer layer 'Heart Disease Hospitalizations' from 'U.S. Heart Disease Hospitalization Rates 2013-2015'. County-level U.S. heart disease hospitalization rates among Medicare beneficiaries, 2013-2015. Dataset developed by the Centers for Disease Control and Prevention, Division for Heart Disease and Stroke Prevention.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7064152ebe314433bf56edfec78d7f7b
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/allhd_hosp/FeatureServer
- Layer: `Heart Disease Hospitalizations` (`esriGeometryPolygon`)
- Owner: `data_cdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
