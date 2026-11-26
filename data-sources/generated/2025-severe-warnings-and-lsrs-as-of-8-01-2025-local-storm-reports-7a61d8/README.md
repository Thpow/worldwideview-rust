# Local Storm Reports (jeffhuffman)

WorldWideView Rust data-source package for `arcgis.7a61d89733df.l1`.

ArcGIS FeatureServer layer 'Local Storm Reports' from '2025 Severe Warnings and LSRs (as of 8/01/2025)'. All SVR, TOR, FFW warnings only for the entire year to date, along with LSRs. Includes LSRs for Flash Flood, Flood, Funnel Cloud, Hail, Tornado, TSTM Wind DMG, and TSTM Wind Gust. Valid 7/23/2025 15:00 UTC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a61d89733df49e993ea143b169bb80b
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/All_Severe_Warnings_and_LSRs_to_date/FeatureServer
- Layer: `Local Storm Reports` (`esriGeometryPoint`)
- Owner: `jeffhuffman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
