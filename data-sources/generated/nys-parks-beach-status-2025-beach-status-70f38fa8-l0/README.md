# NYS Parks Beach Status (2025) — Beach Status

WorldWideView Rust data-source package for `arcgis.70f38fa8dfbe.l0`.

ArcGIS FeatureServer layer 'Beach_Status' from 'NYS Parks Beach Status (2025)'. This public view layer displays the status of New York State Park beaches and the most current water quality test results.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70f38fa8dfbe405da27428840607d4ab
- Service: https://services.arcgis.com/1xFZPtKn1wKC6POA/arcgis/rest/services/2025_Beach_Status_view/FeatureServer
- Layer: `Beach_Status` (`esriGeometryPoint`)
- Owner: `Kellyn.Johnson@parks.ny.gov_nysparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
