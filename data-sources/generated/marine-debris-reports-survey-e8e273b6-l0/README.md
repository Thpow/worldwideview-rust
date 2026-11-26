# Marine Debris Reports — survey

WorldWideView Rust data-source package for `arcgis.e8e273b6e9f9.l0`.

ArcGIS FeatureServer layer 'survey' from 'Marine Debris Reports'. Feature layer connected to BC Marine Trails Site Condition Report survey123 form. Includes SCR records that contain marine debris information or where caretaking actions include the collection of marine debris.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8e273b6e9f94f42955943a61fabb907
- Service: https://services8.arcgis.com/G0h1rMzpOti8zvlB/arcgis/rest/services/Site_Condition_Report_view/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `bcmarinetrails`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
