# Centennial Airport Influence Map — Runways

WorldWideView Rust data-source package for `arcgis.d28cab82503f.l0`.

ArcGIS FeatureServer layer 'Runways' from 'Centennial Airport Influence Map_WFL1'. Made on 3-7-23, with the latest authoritative data from the LGIM to feed into public facing map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d28cab82503f47bb993c29e9cfb6b9f4
- Service: https://services2.arcgis.com/qzGaVFGfQxn25AYB/arcgis/rest/services/Centennial_Airport_Influence_Map_WFL1/FeatureServer
- Layer: `Runways` (`esriGeometryPolyline`)
- Owner: `CentennialOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
