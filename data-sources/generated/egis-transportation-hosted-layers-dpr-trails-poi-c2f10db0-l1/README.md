# eGIS Transportation Hosted Layers — DPR Trails POI

WorldWideView Rust data-source package for `arcgis.c2f10db0459a.l1`.

ArcGIS FeatureServer layer 'DPR_TRAILS_POI' from 'eGIS Transportation Hosted Layers'. This service is a replication of the eGIS_Transportation repository geodatabase as a Hosted Feature Service. The layers in here can be substituted in web maps to use Esri Hosted services as opposed the LA County eGIS servers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2f10db0459a4e23b1a461fa50a06f24
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/eGIS_Transportation_Hosted_Layers/FeatureServer
- Layer: `DPR_TRAILS_POI` (`esriGeometryPoint`)
- Owner: `lacounty_isd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
