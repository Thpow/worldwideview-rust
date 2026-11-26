# Fire Evacuation Centers Public — Fire Evacuation Centers

WorldWideView Rust data-source package for `arcgis.6ca9bd7f34b5.l0`.

ArcGIS FeatureServer layer 'Fire_Evacuation_Centers' from 'Fire_Evacuation_Centers_Public'. Evacuation centers for the active fire incidents in Monterey County, CA, per Monterey County Office of Emergency Services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ca9bd7f34b549028f450287889e8238
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Fire_Evacuation_Centers_Public/FeatureServer
- Layer: `Fire_Evacuation_Centers` (`esriGeometryPoint`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
