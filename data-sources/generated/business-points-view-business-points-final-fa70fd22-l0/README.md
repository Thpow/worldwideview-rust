# Business Points View — Business Points Final

WorldWideView Rust data-source package for `arcgis.fa70fd22a130.l0`.

ArcGIS FeatureServer layer 'Business_Points_Final' from 'Business Points View'. Business points or points of interest symbolized appropriately. They contain the name of the business, Building type and a Building category used for the grouping of symbology. 0 - Other 1 - Airport 2.1 - ATM, 2.2 - Bank, 2.3 Credit Union 3 - Bus Station 4 - Car rental Service 5 - Casino 6 - City Hall 7 - Bar, 7.2 - Night 8 - Cafe 9 - Court House 1

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa70fd22a1304f3c9d305cece9d0328d
- Service: https://services7.arcgis.com/GaT8GzOa0Kqi9sL7/arcgis/rest/services/Business_Points_View/FeatureServer
- Layer: `Business_Points_Final` (`esriGeometryPoint`)
- Owner: `Lsd_KNero`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
