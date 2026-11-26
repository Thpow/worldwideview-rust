# AK Fire Protection Agencies — Fire Management Zones

WorldWideView Rust data-source package for `arcgis.bc92c00fb3cd.l0`.

ArcGIS FeatureServer layer 'Fire_Management_Zones' from 'AK Fire Protection Agencies'. This feature class represents the wildland fire protection areas within Alaska. These data are provided on behalf of the Alaska Wildland Fire Coordinating Group (AWFCG).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc92c00fb3cd4fd4a4383ae42ffce3ca
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/Alaska_Fire_Protection_Agencies/FeatureServer
- Layer: `Fire_Management_Zones` (`esriGeometryPolygon`)
- Owner: `USWFS_AK_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
