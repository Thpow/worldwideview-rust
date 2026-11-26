# MCMS Data — MMO MCMS Point

WorldWideView Rust data-source package for `arcgis.58f5dd0fb704.l1`.

ArcGIS FeatureServer layer 'MMO_MCMS_Point' from 'MCMS_Data'. The marine licensing system under the Marine and Coastal Access Act 2009 (MCAA) has been in force since 6 April 2011. Section 66 of the Act lists the types of activity that are licensable. Broadly these are activities involving a deposit or removal of a substance or object in the UK Marine Area, as defined in Section 42 of the MCAA. The MMO are res

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58f5dd0fb70443dbb54a746b8def89e3
- Service: https://services.arcgis.com/JJzESW51TqeY9uat/arcgis/rest/services/MCMS_Data/FeatureServer
- Layer: `MMO_MCMS_Point` (`esriGeometryMultipoint`)
- Owner: `geography.mmo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
