# Eco Isopluvials

WorldWideView Rust data-source package for `arcgis.d5e6ad8fb03e.l0`.

ArcGIS FeatureServer layer 'Eco_Isopluvials' from 'Eco_Isopluvials'. Average annual rainfall in San Diego County, displayed using contour lines. One inch per line.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5e6ad8fb03e49f3b366d5d721761d24
- Service: https://services.arcgis.com/uEH09Hfm70zI2ZxR/arcgis/rest/services/Eco_Isopluvials/FeatureServer
- Layer: `Eco_Isopluvials` (`esriGeometryPolyline`)
- Owner: `Rizbee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
