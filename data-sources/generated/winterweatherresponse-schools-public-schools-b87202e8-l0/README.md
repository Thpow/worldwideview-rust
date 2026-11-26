# Winter Weather Response Schools — Public Schools

WorldWideView Rust data-source package for `arcgis.b87202e89126.l0`.

ArcGIS FeatureServer layer 'Public Schools' from 'WinterWeatherResponse_Schools'. Map service of schools for the Winter Weather Response app in AGOL

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b87202e891264e4c8e378e03c2449197
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/StormResponse_Schools/FeatureServer
- Layer: `Public Schools` (`esriGeometryPoint`)
- Owner: `WinterWeather_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
