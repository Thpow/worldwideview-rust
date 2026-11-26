# GLAC Loon Lakes Odd Years

WorldWideView Rust data-source package for `arcgis.7ba7c0ba22f3.l0`.

ArcGIS FeatureServer layer 'Loon Lakes Odd Years' from 'GLAC Loon Lakes Odd Years'. Provides the points for each loon lake for use in Common Loon Citizen Science projects on odd years. Each point contains information on the survey site and travel to get there.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ba7c0ba22f34d7293865ac9e7867d34
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Loon_Lakes_Odd_Years/FeatureServer
- Layer: `Loon Lakes Odd Years` (`esriGeometryPoint`)
- Owner: `JBelt@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
