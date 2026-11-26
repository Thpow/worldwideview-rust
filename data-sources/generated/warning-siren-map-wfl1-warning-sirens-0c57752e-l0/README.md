# Warning Siren Map — Warning Sirens

WorldWideView Rust data-source package for `arcgis.0c57752e7aa6.l0`.

ArcGIS FeatureServer layer 'Warning Sirens' from 'Warning Siren Map_WFL1'. A GIS warning siren website provides an interactive map that displays the locations and coverage areas of all emergency warning sirens within a community. Users can zoom in to view specific siren placement, identify which siren serves their home or business, and see operational status updates during severe weather events. The site offers easy-to-un

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c57752e7aa64307bc132c0d2893a37a
- Service: https://services2.arcgis.com/wTcQ72xtx5Lnk2YJ/arcgis/rest/services/Warning_Siren_Map_WFL1/FeatureServer
- Layer: `Warning Sirens` (`esriGeometryPoint`)
- Owner: `buchanancogis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
