# Farmers Market Vendor Public View — Vendor Stalls

WorldWideView Rust data-source package for `arcgis.ffbb967b9bed.l0`.

ArcGIS FeatureServer layer 'Vendor_Stalls' from 'Farmers Market Vendor Public View'. View of Farmers Market Vendor and Parking Stall locations visible to the public. The data in this service will change week to week.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ffbb967b9bed4b77989051f362435559
- Service: https://services1.arcgis.com/YQsWDBr0DjMtoTQo/arcgis/rest/services/Farmers_Market_Vendor_Public_View/FeatureServer
- Layer: `Vendor_Stalls` (`esriGeometryPolygon`)
- Owner: `chris.sims.op`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
