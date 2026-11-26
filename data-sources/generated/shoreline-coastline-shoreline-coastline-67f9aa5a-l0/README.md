# Shoreline Coastline

WorldWideView Rust data-source package for `arcgis.67f9aa5aad32.l0`.

ArcGIS FeatureServer layer 'Shoreline_Coastline' from 'Shoreline Coastline'. The vertical datum for the shoreline should be mean sea high water in tidal maritime zone or normal water. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67f9aa5aad3248028df65e8e704ecca6
- Service: https://services-eu1.arcgis.com/2zdLB7oo67wV4Ezg/arcgis/rest/services/Shoreline_Coastline/FeatureServer
- Layer: `Shoreline_Coastline` (`esriGeometryPolyline`)
- Owner: `ecunningham@marine.ie_ie_marine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
