# USDM ME town record

WorldWideView Rust data-source package for `arcgis.bc9f518f1e49.l0`.

ArcGIS FeatureServer layer 'USDM_ME_town_record' from 'USDM_ME_town_record'. This shapefile contains a record of weekly U.S. Drought Monitor drought classifications and occurrences of notable drought events (where severe drought (D2) occurs for 8 weeks of greater or extreme drought (D3) occurs at any time) joined to towns and townships in the State of Maine.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc9f518f1e494a7a89880f0462de2423
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/USDM_ME_town_record/FeatureServer
- Layer: `USDM_ME_town_record` (`esriGeometryPolygon`)
- Owner: `Samuel.G.Roy@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
