# Nutrients Annual Climatologies — Nitrate Annual Mean

WorldWideView Rust data-source package for `arcgis.b12ec8fd42b0.l0`.

ArcGIS FeatureServer layer 'Nitrate Annual Mean' from 'Nutrients Annual Climatologies'. Annual mean climatologies for Nitrate, Phosphate, and Silicate, derived from NOAA World Ocean Atlas long-term composite data spanning 1955 to 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b12ec8fd42b0429d9dab223d1f623826
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NutrientsAnnualClimatologies/FeatureServer
- Layer: `Nitrate Annual Mean` (`esriGeometryPolygon`)
- Owner: `nccos_msp_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
