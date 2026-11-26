# Homicides 2018

WorldWideView Rust data-source package for `arcgis.e033f34f5d54.l0`.

ArcGIS FeatureServer layer 'Homicides 2018' from 'Shootings_ Homicides in Rochester NY in 2018 _ 2019_WFL1'. This map shows data for the change over time in homicides and shootings in 2018 and 2019 in Rochester NY.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e033f34f5d544a3da80da4bde266bcd6
- Service: https://services8.arcgis.com/adKaiO80l2BGynqX/arcgis/rest/services/Shootings__Homicides_in_Rochester_NY_in_2018___2019_WFL1/FeatureServer
- Layer: `Homicides 2018` (`esriGeometryPoint`)
- Owner: `software_licensing_lyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
