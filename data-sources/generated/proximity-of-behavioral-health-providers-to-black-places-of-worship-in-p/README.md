# Proximity of Behavioral Health Providers to Black Places of Worship in Philadelphia — BlackFaith

WorldWideView Rust data-source package for `arcgis.654ec1bda5b4.l0`.

ArcGIS FeatureServer layer 'BlackFaith' from 'Proximity of Behavioral Health Providers to Black Places of Worship in Philadelphia_WFL1'. Multiple ring buffers (600 and 1200 ft) indicating proximity of behavioral health providers to black faith sites (places of worship). Black faith sites were identified through the IRS publicly available Places of Worship national dataset, which uses 503(1) c licensing information to identify these sites, and which was last updated in 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=654ec1bda5b44f91a5be04d9729ea59d
- Service: https://services3.arcgis.com/9nfxWATFamVUTTGb/arcgis/rest/services/Proximity_of_Behavioral_Health_Providers_to_Black_Places_of_Worship_in_Philadelphia_WFL1/FeatureServer
- Layer: `BlackFaith` (`esriGeometryPoint`)
- Owner: `Helena.Jeudin_UPenn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
