# Power Plants in the U.S. — PowerPlants US EIA (Federal User Community)

WorldWideView Rust data-source package for `arcgis.b063316fac73.l0`.

ArcGIS FeatureServer layer 'PowerPlants_US_EIA' from 'Power Plants in the U.S.'. This feature layer, utilizing data from the Energy Information Administration, depicts all operable electric generating plants by energy source in the United States. This layer is checked monthly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b063316fac7345dba4bae96eaa813b2f
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Power_Plants_in_the_US/FeatureServer
- Layer: `PowerPlants_US_EIA` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
