# Boat Launch (Fee May Apply)

WorldWideView Rust data-source package for `arcgis.3e6aa7a60249.l0`.

ArcGIS FeatureServer layer 'Boat Launch (Fee May Apply)' from 'Boat Launch (Fee May Apply)'. A layer with location data for public and private boat launches near and around Edwin B. Forsythe NWR, used for accessing Refuge lands for public uses like waterfowl hunting. Information on whether fees are required are also included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e6aa7a602494808b3cebe115f8a872e
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/Boat_Launch_(Fee_May_Apply)/FeatureServer
- Layer: `Boat Launch (Fee May Apply)` (`esriGeometryPoint`)
- Owner: `joseph_smith@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
