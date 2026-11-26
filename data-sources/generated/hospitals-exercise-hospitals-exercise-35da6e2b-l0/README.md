# Hospitals - Exercise

WorldWideView Rust data-source package for `arcgis.35da6e2b3348.l0`.

ArcGIS FeatureServer layer 'Hospitals - Exercise' from 'hospitals_exercise'. This service comprises two layers. The first are the observed stages of the river gauges. The second layer shows the maximum forecasted river stage value within the next 48 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35da6e2b334846b38fee564f89b99851
- Service: https://services2.arcgis.com/jWXb6JPWtBjOCalT/arcgis/rest/services/hospitals_exercise/FeatureServer
- Layer: `Hospitals - Exercise` (`esriGeometryPoint`)
- Owner: `wolfeb_MOSEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
