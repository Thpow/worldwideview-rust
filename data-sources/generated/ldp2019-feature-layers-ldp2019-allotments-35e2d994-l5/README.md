# LDP2019 feature layers — LDP2019 Allotments

WorldWideView Rust data-source package for `arcgis.35e2d994b53f.l5`.

ArcGIS FeatureServer layer 'LDP2019_Allotments' from 'LDP2019 feature layers'. Dundee Local Plan Review 2019 sets out detailed policies and specific proposals for the development and land use of land that guide planning decisions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35e2d994b53f42b990e4000f0f71c0f7
- Service: https://services.arcgis.com/GlZ1P6ksdiXNYhvC/arcgis/rest/services/LDP2019_WFL1/FeatureServer
- Layer: `LDP2019_Allotments` (`esriGeometryPoint`)
- Owner: `gis_dundeecity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
