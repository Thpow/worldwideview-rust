# Countries WWS Cov2

WorldWideView Rust data-source package for `arcgis.f9b41ef3cf0e.l0`.

ArcGIS FeatureServer layer 'CountriesWWSCov2' from 'CountriesWWSCov2'. Country locations that are sampling wastewater for SARS-CoV-2. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9b41ef3cf0e4fb6969bce7362abfea6
- Service: https://services2.arcgis.com/wx8u046p68e0iGuj/arcgis/rest/services/CountriesWWSCov2/FeatureServer
- Layer: `CountriesWWSCov2` (`esriGeometryPoint`)
- Owner: `cnaughton2_ucmerced`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
