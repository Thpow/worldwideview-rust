# PUC Water Sewer

WorldWideView Rust data-source package for `arcgis.4eb273dc220f.l0`.

ArcGIS FeatureServer layer 'PUC_WATER_02062024' from 'PUC_Water_Sewer'. This dataset is used by PUCT's Water Utility Regulation Division to maintain a current spatial inventory of all CCNs. This information is used by state and local governmental agencies, water and sewer utility service purveyors, and the public. This layer shows the official water CCN service areas that have been designated by the PUCT. All CCNs go t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4eb273dc220f46e3b982554c95af5d7f
- Service: https://utility.arcgis.com/usrsvcs/servers/4eb273dc220f46e3b982554c95af5d7f/rest/services/Hosted/PUC_Water_Sewer/FeatureServer
- Layer: `PUC_WATER_02062024` (`esriGeometryPolygon`)
- Owner: `levi.briggs_tole`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
