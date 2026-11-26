# Journey of the MS St. Louis — survey

WorldWideView Rust data-source package for `arcgis.4a5fc83c046c.l0`.

ArcGIS FeatureServer layer 'survey' from 'Journey of the MS St. Louis'. For 35 uncertain days in 1939, the MS St. Louis traversed the Atlantic - from Europe to North America and back - carrying more than 900 passengers, most of them Jewish refugees seeking a haven from Nazi persecution. A fast-moving political landscape quickly turned the fate of the ship into an international news story, culminating in an unprecedente

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a5fc83c046c4238bd3be8fad4d9aae3
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/survey123_4f2c78b9a4f7455bbc8905c2e7248b12/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
