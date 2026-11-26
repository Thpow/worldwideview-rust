# Agricultural Production Regions — Shellfish Locations

WorldWideView Rust data-source package for `arcgis.66f3fe0f009e.l1`.

ArcGIS FeatureServer layer 'Shellfish Locations' from 'Agricultural Production Regions'. Agriculture production region layers include: Grapes/Wine, Apples, Potatoes, Raspberries, Wheat, Dairy Facilities, Shellfish Locations & Growing Regions, and Commercial Fish Activities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66f3fe0f009e4ca681ae92a34025aa24
- Service: https://services.arcgis.com/IYrj3otxNjPsrTRD/arcgis/rest/services/WSDOT_Ag_Production_Regions/FeatureServer
- Layer: `Shellfish Locations` (`esriGeometryPoint`)
- Owner: `sfp_wsdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
