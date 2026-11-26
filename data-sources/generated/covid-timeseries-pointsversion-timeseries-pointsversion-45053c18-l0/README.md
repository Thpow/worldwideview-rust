# COVID TimeSeries Points Version

WorldWideView Rust data-source package for `arcgis.45053c18c39f.l0`.

ArcGIS FeatureServer layer 'TimeSeries_PointsVersion' from 'COVID_TimeSeries_PointsVersion'. Time Series data for the outbreak of COVID-19 throughout Florida, 3/1/2020 through 5/15/2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45053c18c39f485f9ed344b805665052
- Service: https://services1.arcgis.com/sQOueNHZBxRJjRN3/arcgis/rest/services/COVID_TimeSeries_PointsVersion/FeatureServer
- Layer: `TimeSeries_PointsVersion` (`esriGeometryPoint`)
- Owner: `U64884337_usflibrary`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
