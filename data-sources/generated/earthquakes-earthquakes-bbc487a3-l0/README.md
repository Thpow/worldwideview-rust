# Earthquakes: Earthquakes

WorldWideView Rust data-source package for `arcgis.bbc487a31935.l0`.

ArcGIS FeatureServer layer 'Earthquakes' from 'Earthquakes'. Earthquakes in Kansas with magnitude and times. Data was collected by the Kansas Geological Survey Exploration Services program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bbc487a3193541f9992690c1c90b4557
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Earthquakes/FeatureServer
- Layer: `Earthquakes` (`esriGeometryPoint`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
