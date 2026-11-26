# Coral Protection Areas

WorldWideView Rust data-source package for `arcgis.5f7633379c42.l0`.

ArcGIS FeatureServer layer 'Coral Protection Areas' from 'Coral Protection Areas'. These data represent coral protection areas along the Northeast and mid-Atlantic U.S. continental shelf and slope.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f7633379c42411abdb53a498a4a9141
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/CoralProtectionAreas/FeatureServer
- Layer: `Coral Protection Areas` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
