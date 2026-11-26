# OR Coastal GRPs Logistics — WRRL Resources

WorldWideView Rust data-source package for `arcgis.da9f0c79f187.l2`.

ArcGIS FeatureServer layer 'WRRL Resources' from 'OR Coastal GRPs Draft Logistics'. Potential staging areas, boat launches, and other draft logistical datasets for Oregon's three coastal geographic oil spill response plans.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da9f0c79f1874832abd3b8a5286d912f
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Coastal_GRP_Draft_Logistics_public_view/FeatureServer
- Layer: `WRRL Resources` (`esriGeometryPoint`)
- Owner: `sarah.idczak_DEQ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
