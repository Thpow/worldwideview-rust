# Risk — Flood

WorldWideView Rust data-source package for `arcgis.fda4cdf469bc.l0`.

ArcGIS FeatureServer layer 'Flood' from 'Risk'. Louisville Metro Hazard Mitigation - Risk

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fda4cdf469bc4a1b8a99b47cbcd25d58
- Service: https://services1.arcgis.com/79kfd2K6fskCAkyg/arcgis/rest/services/Risk/FeatureServer
- Layer: `Flood` (`esriGeometryPolygon`)
- Owner: `megan.tucker_Metro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
