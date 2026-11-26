# Surface and Underground Coal Mines in the U.S. — CoalMines US EIA

WorldWideView Rust data-source package for `arcgis.03b7a02fb9c2.l0`.

ArcGIS FeatureServer layer 'CoalMines_US_EIA' from 'Surface and Underground Coal Mines in the U.S.'. This feature layer, utilizing data from the Energy Information Administration, displays all operating surface and underground coal mines in the United States by total production in short tons. This layer is checked monthly for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03b7a02fb9c2496791822964cfaa7670
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Surface_and_Underground_Coal_Mines_in_the_US/FeatureServer
- Layer: `CoalMines_US_EIA` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
