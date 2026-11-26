# Road Centreline (Public View) — LA Road Centreline

WorldWideView Rust data-source package for `arcgis.18ed5b365fcc.l0`.

ArcGIS FeatureServer layer 'LA_Road_Centreline' from 'Road Centreline (Public View)'. Authoritative source for official road name and civic address informaiton for the County of Lennox and Addington and its Member Municipalities. ROADS SHOWN RELATE TO ADDRESSING ONLY - NO DETERMINATION OF MUNICIPAL MAINTENANCE

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18ed5b365fcc4559ac134cf0e6231ce3
- Service: https://services.arcgis.com/YmmKxwNVvLQW5zcm/arcgis/rest/services/LA_Roads_(View)/FeatureServer
- Layer: `LA_Road_Centreline` (`esriGeometryPolyline`)
- Owner: `LA_County_RB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
