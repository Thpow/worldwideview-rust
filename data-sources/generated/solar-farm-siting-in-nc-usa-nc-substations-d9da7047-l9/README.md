# Solar Farm Siting in NC, USA — NC Substations

WorldWideView Rust data-source package for `arcgis.d9da7047e43d.l9`.

ArcGIS FeatureServer layer 'NC_Substations' from 'Solar Farm Siting in NC, USA'. This map presents 157 potential locations for solar farm installation in North Carolina based on land qualifications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9da7047e43d44e38b5b80a0b7041f8f
- Service: https://services1.arcgis.com/aT1T0pU1ZdpuDk1t/arcgis/rest/services/Final_Part_1__Potential_Sites_for_Solar_Farm_Installation_in_NC_WFL1/FeatureServer
- Layer: `NC_Substations` (`esriGeometryPoint`)
- Owner: `knfontan_NCSU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
