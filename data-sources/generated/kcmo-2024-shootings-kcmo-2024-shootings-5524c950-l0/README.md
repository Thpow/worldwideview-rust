# KCMO 2024 shootings

WorldWideView Rust data-source package for `arcgis.5524c9505077.l0`.

ArcGIS FeatureServer layer 'KCMO_2024_shootings' from 'KCMO_2024_shootings'. Shootings for 2024 in KCMO Neighborhoods. Updated through week 32.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5524c95050774cad8e275c3e760581ca
- Service: https://services3.arcgis.com/4LOAHoFXfea6Y3Et/arcgis/rest/services/KCMO_2024_shootings/FeatureServer
- Layer: `KCMO_2024_shootings` (`esriGeometryPolygon`)
- Owner: `UJCho@JACKSONGOV.ORG_jacksoncomo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
