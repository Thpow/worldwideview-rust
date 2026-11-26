# Census Tracts Qualified Opportunity Zones — Census Tracts

WorldWideView Rust data-source package for `arcgis.690766c90bc7.l0`.

ArcGIS FeatureServer layer 'Census Tracts' from 'Census_Tracts_Qualified_Opportunity_Zones'. Census tracts that have been verified as qualified economic opportunity zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=690766c90bc74ab68162caa12409aae9
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/Census_Tracts_Qualified_Opportunity_Zones/FeatureServer
- Layer: `Census Tracts` (`esriGeometryPolygon`)
- Owner: `CVaillancourt_EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
