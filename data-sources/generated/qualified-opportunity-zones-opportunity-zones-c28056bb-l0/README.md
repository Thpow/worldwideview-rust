# Qualified Opportunity Zones: Opportunity_Zones

WorldWideView Rust data-source package for `arcgis.c28056bb1d37.l0`.

ArcGIS FeatureServer layer 'Opportunity_Zones' from 'Qualified Opportunity Zones'. This feature layer, utilizing data from the U.S. Department of the Treasury, depicts all opportunity zones in the United States. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c28056bb1d374d35936224b20f951b4a
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Opportunity_Zones_1/FeatureServer
- Layer: `Opportunity_Zones` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
