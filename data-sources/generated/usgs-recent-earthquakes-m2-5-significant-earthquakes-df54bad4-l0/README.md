# USGS Recent Earthquakes (M2.5) — Significant Earthquakes

WorldWideView Rust data-source package for `arcgis.df54bad4a4d8.l0`.

ArcGIS FeatureServer layer 'Significant Earthquakes' from 'USGS Recent Earthquakes (M2.5)'. Recent earthquake feature service from the USGS GeoJSON livefeed

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df54bad4a4d84bbea67699c1a1bc7cc0
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Recent_Earthquakes/FeatureServer
- Layer: `Significant Earthquakes` (`esriGeometryPoint`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
