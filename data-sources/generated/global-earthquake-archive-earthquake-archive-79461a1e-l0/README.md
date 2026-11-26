# Global Earthquake Archive: Earthquake_Archive

WorldWideView Rust data-source package for `arcgis.79461a1ec097.l0`.

ArcGIS FeatureServer layer 'Earthquake_Archive' from 'Global Earthquake Archive'. This layer displays historical earthquake information from the USGS Prompt Assessment of Global Earthquakes for Response (PAGER) program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79461a1ec0974301bde274177c7108bd
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Historical_Quakes/FeatureServer
- Layer: `Earthquake_Archive` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
