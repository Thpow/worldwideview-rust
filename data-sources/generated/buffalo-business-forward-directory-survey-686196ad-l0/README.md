# Buffalo Business Forward Directory — survey

WorldWideView Rust data-source package for `arcgis.686196adec62.l0`.

ArcGIS FeatureServer layer 'survey' from 'Buffalo Business Forward Directory'. A directory of Buffalo businesses collected through a registration survey, including contact details, services, business type, ownership status, and update preferences.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=686196adec6241ccafbdffd99fa0958e
- Service: https://services8.arcgis.com/BMPgiPHUrkqJdtki/arcgis/rest/services/Open_Business_Listing_View/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `CityOfBuffalo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
