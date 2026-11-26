# AFPP Airport Flight Path Protection Overlay Layer — AFPP - Airport Flight Path Protection

WorldWideView Rust data-source package for `arcgis.1e54a9533cc3.l0`.

ArcGIS FeatureServer layer 'AFPP - Airport Flight Path Protection Overlay' from 'AFPP Airport Flight Path Protection Overlay Layer'. Airport Flight Path Protection Overlay. See 21A.34.040. Includes limits on uses in each influence zone, limits on height, and requires certain building air circulation features. Source: CitySDE Server, August 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e54a9533cc34721a675b9bc7f05740b
- Service: https://services.arcgis.com/mMBpeYj0vPFotzbe/arcgis/rest/services/AFPP_Airport_Flight_Path_Protection_Overlay_Layer/FeatureServer
- Layer: `AFPP - Airport Flight Path Protection Overlay` (`esriGeometryPolygon`)
- Owner: `daniel.echeverria_slcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
