# covid19 invasive Ventilators utilization archive

WorldWideView Rust data-source package for `arcgis.f3dfe725b3a0.l0`.

ArcGIS FeatureServer layer 'historic_06302020' from 'covid19_invasiveVentilators_utilization_archive'. Daily reporting of invasive ventilator utilization in response to COVID-19 outbreak as reported by participating members of MD/DC Society for Respiratory Care .

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3dfe725b3a04b53a319f5429adc84a4
- Service: https://services1.arcgis.com/X3lKekbdaBmNjCHu/arcgis/rest/services/covid19_invasiveVentilators_utilization_historic/FeatureServer
- Layer: `historic_06302020` (`esriGeometryPoint`)
- Owner: `ESRGCoop`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
